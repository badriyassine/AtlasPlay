//! Native playback is isolated from the cab and opens only the shipped station addresses.
//! Commands and replies carry a tune number so a late error cannot affect a later station.
use std::sync::{Arc, atomic::{AtomicBool, Ordering}, mpsc::{self, Receiver, Sender}};
use std::time::Duration;
use windows::{
    Foundation::{TypedEventHandler, Uri},
    Media::{Core::MediaSource, Playback::{MediaPlaybackState,MediaPlayer,MediaPlayerFailedEventArgs}},
    Win32::System::WinRT::{RoInitialize,RoUninitialize,RO_INIT_MULTITHREADED},
    core::HSTRING,
};

pub enum Request {
    Tune { number: u32, index: usize, level: f64 },
    Stop(u32),
    Volume(u32,f64),
    Clear,
}

pub struct Radio {
    tx: Sender<Request>,
    pub changes: Receiver<(u32,bool)>,
}
struct Stream {
    number:u32,
    player: MediaPlayer,
    failed: Arc<AtomicBool>,
    playing:bool,
    stalled:Option<std::time::Instant>,
}
impl Drop for Stream {
    fn drop(&mut self) {
        let _=self.player.Pause();
        let _=self.player.Close();
    }
}
impl Stream {
    fn open(number:u32, url:&str, level:f64)->windows::core::Result<Self>{
        let source=MediaSource::CreateFromUri(&Uri::CreateUri(&HSTRING::from(url))?)?;
        let player=MediaPlayer::new()?;
        let failed=Arc::new(AtomicBool::new(false));
        let signal=failed.clone();
        player.MediaFailed(&TypedEventHandler::<MediaPlayer,MediaPlayerFailedEventArgs>::new(move |_,args|{
            if let Some(e)=args.as_ref() {
                crate::log!("Radio: native decoder failed ({:?})",e.Error());
            }
            signal.store(true,Ordering::Release);
            Ok(())
        }))?;
        player.SetAutoPlay(false)?;
        player.SetVolume(level.clamp(0.,1.))?;
        player.SetIsMuted(false)?;
        player.SetSource(&source)?;
        player.Play()?;
        Ok(Self {number, player, failed, playing:false, stalled:None})
    }
}

impl Radio {
    pub fn new()->Self{
        let (tx,rx)=mpsc::channel();
        let (send,changes)=mpsc::channel();
        std::thread::spawn(move || {
            // SAFETY: this dedicated thread owns its WinRT apartment and releases its player before shutdown.
            let initialized=unsafe {RoInitialize(RO_INIT_MULTITHREADED)}.is_ok();
            let urls:Vec<String>=serde_json::from_str(include_str!("radio-presets.json")).unwrap_or_default();
            let mut stream:Option<Stream>=None;
            loop {
                let wait=if stream.is_some(){Duration::from_millis(250)}else{Duration::from_secs(120)};
                match rx.recv_timeout(wait) {
                    Ok(Request::Tune{number,index,level})=>{
                        drop(stream.take());
                        if initialized && let Some(url)=urls.get(index) {
                            match Stream::open(number,url,level) {
                                Ok(started)=>stream=Some(started),
                                Err(error)=>crate::log!("Radio: cannot open preset {}: {error}", index+1),
                            }
                        }
                        if stream.is_none(){let _=send.send((number,false));}
                    },
                    Ok(Request::Stop(n))=>if stream.as_ref().is_some_and(|s|s.number==n){stream=None},
                    Ok(Request::Clear)=>stream=None,
                    Ok(Request::Volume(n,v))=>if let Some(s)=&stream && s.number==n {
                        let _=s.player.SetVolume(v.clamp(0.,1.));
                    },
                    Err(mpsc::RecvTimeoutError::Disconnected)=>break,
                    Err(mpsc::RecvTimeoutError::Timeout)=>{}
                }
                if let Some(s)=&mut stream{
                    let state=s.player.PlaybackSession().and_then(|p|p.PlaybackState());
                    if matches!(state,Ok(MediaPlaybackState::Playing)) {
                        s.stalled=None;
                    } else if s.playing {
                        s.stalled.get_or_insert_with(std::time::Instant::now);
                    }
                    if s.stalled.is_some_and(|start| start.elapsed()>=Duration::from_secs(12)) ||
                        s.failed.load(Ordering::Acquire) || state.is_err() ||
                        (s.playing && matches!(state,Ok(MediaPlaybackState::None | MediaPlaybackState::Paused))) {
                        let _=send.send((s.number,false));
                        stream=None;
                    }else if matches!(state,Ok(MediaPlaybackState::Playing)) && !s.playing{
                        s.playing=true;
                        let _=send.send((s.number,true));
                    }
                }
            }
            drop(stream);
            if initialized {
                // SAFETY: balances this thread's successful RoInitialize.
                unsafe { RoUninitialize() };
            }
        });
        Self{tx,changes}
    }
    pub fn request(&self,request:Request){let _=self.tx.send(request);}
}
