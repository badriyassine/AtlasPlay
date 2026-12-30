//! AtlasPlay's Win32 launcher. The UI thread never reads the game's archives.
//! A single worker at a time performs game checks or changes requested by the user.
use super::*;
use crate::desktop;
use crate::update::{self, Updates, Panel};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use tauri::async_runtime::block_on;
use westplay_host::maps::{MapStage, MapStatus};
use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
use windows::core::w;

unsafe extern "C" {
    fn atlas_window(path: *const u16, version:*const u16) -> i32;
    fn atlas_present(fields: *const *const u16, percent: i32, flags: i32);
    fn atlas_event() -> i32;
    fn atlas_update_button(phase:i32);
    fn atlas_choose(labels: *const *const u16, len: i32) -> i32;
    fn atlas_hwnd() -> isize;
    fn atlas_minimize();
    fn atlas_restore();
    fn atlas_finish();
}
const BUSY: i32 = 1;
const SETTINGS: i32 = 2;
const REMOVE: i32 = 4;
const WARN: i32 = 8;
const GOOD: i32 = 16;
const BUILDING: i32 = 32;
const BACK: i32 = 64;
const SOFTWARE: i32 = 128;
const LATER: i32 = 256;
const RETURN: i32 = 512;
// Native button IDs in app/native/window.c, separate from setup and update actions.
const DONATE: i32 = 8;
const STAR: i32 = 9;
fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

struct Page {
    title: &'static str,
    intro: &'static str,
    status: String,
    detail: String,
    cta: &'static str,
    percent: i32,
    flags: i32,
}
impl Page {
    fn draw(&self, game: Option<&GameInfo>) {
        if self.flags & SOFTWARE != 0 {
            self.render(&format!("Installed version   {}",update::VERSION),update::REPO);
            return
        }
        let name = game.map(|g| g.kind.name()).unwrap_or("No game selected");
        let path = game.map(|g| g.dir.to_string_lossy().into_owned()).unwrap_or_else(|| "Select a game folder to continue".into());
        self.render(name,&path)
    }
    fn render(&self,name:&str,path:&str) {
        let strings = [self.title, self.intro, name, path, &self.status, &self.detail, self.cta].map(wide);
        let ptrs = strings.each_ref().map(|s| s.as_ptr());
        // SAFETY: the window copies all seven NUL-terminated strings before it returns.
        unsafe { atlas_present(ptrs.as_ptr(), self.percent, self.flags) };
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Mode { Home, Review, VerifyRemoval, Authorize(bool), Error, Scan, Check, Installing, Removing }
#[derive(Clone, Copy)]
enum Action { None, Browse, Check, Install(bool), Remove(bool), Minimize, RetryMap, Home }
enum Done { Found(SetupState), Reviewed(String), Changed, Permission(bool) }
type Work = Receiver<Result<Done,String>>;

fn work(app: &AppHandle, mode: Mode, path: PathBuf, elevated: bool) -> Work {
    let (tx,rx) = mpsc::channel();
    let app = app.clone();
    std::thread::spawn(move || {
        let do_work = || -> Result<Done,String> {
            if mode == Mode::Scan { return block_on(setup_state(app.state())).map(Done::Found); }
            if game_running() { return Err("Close ETS2 and ATS before changing the dashboard.".into()); }
            if mode == Mode::Check {
                let check = block_on(check_game(path,app.state()))?;
                if let Some(problem) = check.mod_problem { return Err(problem); }
                if !check.other_apps.is_empty() { return Err("Another dashboard is installed. Remove its integration first.".into()); }
                let mut text = if check.plugin == "different" {
                    "This replaces the existing dashboard plugin and builds the updated truck display.".to_string()
                } else { "This installs the game plugin and builds the truck display from your game files.".to_string() };
                if !check.game.tested { text.push_str(" This game version is untested."); }
                return Ok(Done::Reviewed(text));
            }
            let removal = mode == Mode::Removing;
            let (outcome,problem,ok) = if removal {
                let report = block_on(uninstall_from_game(elevated,app.state()))?;
                (report.plugin,report.mod_error,report.done)
            } else {
                let report = block_on(install_into_game(path,elevated,app.state()))?;
                (report.plugin,report.mod_error,report.done)
            };
            if let Some(problem) = problem { return Err(problem); }
            if ok {
                if removal {
                    app.state::<SetupStore>().0.update(|r| *r=Record::default())?;
                } else { finish_setup(app.state())?; }
                return Ok(Done::Changed);
            }
            match outcome {
                PluginOutcome::NeedsAdministrator if !elevated => Ok(Done::Permission(removal)),
                PluginOutcome::InUse => Err("The game is running. Close it and try again.".into()),
                PluginOutcome::Declined => Err("Windows permission was declined. Your setup is incomplete.".into()),
                PluginOutcome::Failed { error } => Err(error),
                _ => Err("The dashboard could not be installed. Check the game folder permissions.".into()),
            }
        };
        let _ = tx.send(do_work());
    });
    rx
}

struct Launcher {
    games: Vec<GameInfo>,
    index: usize,
    installed: Vec<PathBuf>,
    upgrade: Vec<PathBuf>,
    finished: bool,
    mode: Mode,
    detail: String,
    worker: Option<Work>,
}

impl Launcher {
    fn game(&self) -> Option<&GameInfo> { self.games.get(self.index) }
    fn path(&self) -> PathBuf { self.game().map(|g|g.dir.clone()).unwrap_or_default() }
    fn begin(&mut self,app:&AppHandle,mode:Mode,elevate:bool) {
        self.mode=mode;
        self.worker=Some(work(app,mode,self.path(),elevate));
    }
    fn update(&mut self,app:&AppHandle) {
        let Some(job) = &self.worker else {return};
        let result = match job.try_recv() {
            Ok(r) => r,
            Err(TryRecvError::Empty) => return,
            Err(_) => Err("The setup task stopped unexpectedly. Open the log for details.".into())
        };
        self.worker=None;
        match result {
            Ok(Done::Found(state)) => {
                let old=self.path();
                self.installed=state.games.iter().map(|g|g.dir.clone()).collect();
                self.upgrade=state.outdated.into_iter().map(|g|g.dir).collect();
                self.finished=state.finished;
                self.games=state.games;
                for game in state.found { if !self.games.iter().any(|g|g.dir==game.dir){self.games.push(game);} }
                self.index=self.games.iter().position(|g|g.dir==old).unwrap_or(0);
                self.mode=Mode::Home;
            }
            Ok(Done::Reviewed(text)) => {self.mode=Mode::Review; self.detail=text;}
            Ok(Done::Changed) => self.begin(app,Mode::Scan,false),
            Ok(Done::Permission(remove)) => self.mode=Mode::Authorize(remove),
            Err(e) => {
                log!("AtlasPlay setup: {e}");
                self.detail=match e.as_str(){
                    "gameGone" => "The game folder could not be found. Select Change to locate it again.".into(),
                    "noPlugin" => "The game plugin is missing. Reinstall AtlasPlay.".into(),
                    "noDocuments" => "Windows could not locate the Documents folder.".into(),
                    _ => e,
                };
                self.mode=Mode::Error;
            }
        }
    }
    fn browse(&mut self,menu:bool){
        let names:Vec<_>=self.games.iter().map(|g|wide(&format!("{}    {}",g.kind.name(),g.dir.display()))).collect();
        let items:Vec<_>=names.iter().map(|s|s.as_ptr()).collect();
        // SAFETY: menu items live until the popup has closed. The folder picker uses the native window handle.
        let answer=if menu && !items.is_empty() {unsafe{atlas_choose(items.as_ptr(),items.len() as i32)}} else {50};
        if answer>=100 && ((answer-100) as usize)<items.len(){ self.index=(answer-100) as usize; self.mode=Mode::Home; }
        if answer==50 {
            // SAFETY: this is called only between atlas_window and atlas_finish on the same thread.
            if let Some(folder)=pick::folder(unsafe {atlas_hwnd()},"Choose your ETS2 or ATS game folder") {
                if let Some(game)=Game::recognise(&folder) {
                    if let Some(i)=self.games.iter().position(|g|g.dir==game.dir){self.index=i;}
                    else{self.index=self.games.len();self.games.push(GameInfo::from(&game));}
                    self.mode=Mode::Home;
                }else{self.mode=Mode::Error;self.detail="Choose the game installation folder that contains bin and base.scs.".into();}
            }
        }
    }
    fn view(&self) -> (Page,Action) {
        use Action::*;
        let selected=self.path();
        let installed=self.installed.contains(&selected);
        let outdated=self.upgrade.contains(&selected) || (installed && !self.finished);
        let mut flags=if self.installed.is_empty(){0}else{REMOVE};
        if self.worker.is_none() { flags|=SETTINGS; }
        let page=|title, intro, status:&str, detail:&str, cta, percent, f, action|
            (Page{title,intro,status:status.into(),detail:detail.into(),cta,percent,flags:f},action);
        match self.mode {
            Mode::Scan | Mode::Check | Mode::Installing | Mode::Removing => {
                let (title,info)=match self.mode {
                    Mode::Scan=>("Finding your games","Checking Steam and your saved AtlasPlay setup."),
                    Mode::Check=>("Checking your game","Reading the game version, profiles and supported truck screens."),
                    Mode::Removing=>("Removing the dashboard","Removing the plugin and the dashboard mod."),
                    _=>("Installing the dashboard","Building the truck display and installing the game plugin.")
                };
                return page(title,info,"Working","Keep your games closed until setup finishes.","Please wait",-2,BUSY,None);
            }
            Mode::Review=>return page("Ready to install","Keep the game closed and back up your profile before continuing.",
                "Game files checked",&self.detail,"Install dashboard",100,GOOD|BACK,Install(false)),
            Mode::VerifyRemoval=>return page("Remove the dashboard?","This removes the plugin and dashboard mod from all configured games.",
                "Confirm removal","Close your games first. AtlasPlay stays on this PC.","Remove from games",-1,WARN|BACK,Remove(false)),
            Mode::Authorize(removal)=>return page("Permission required","Windows needs permission to change the plugin in your game folder.",
                "Waiting for approval","Continue to open the Windows permission prompt.","Continue",-1,BACK,
                if removal{Remove(true)}else{Install(true)}),
            Mode::Error=>return page("Action needed","Your setup window is still available. You can open the log below.",
                "AtlasPlay could not finish",&self.detail,"Back to dashboard",-1,WARN,Home),
            Mode::Home=>{}
        }
        let Some(game)=self.game() else {
            return page("Choose your game","Select the installation folder for Euro Truck Simulator 2 or American Truck Simulator.",
                "No game found","Choose the folder that contains bin and base.scs.","Browse for game",-1,flags,Browse);
        };
        if !installed {
            let version=game.version.as_deref().map_or_else(||"Game detected".into(),|v|format!("Game detected  ·  {v}"));
            return page("Set up your dashboard","Check the selected game before installing AtlasPlay. Use Change to choose a different folder.",
                &version,"AtlasPlay will check your game version, profiles and available truck screens.","Check game",-1,flags,Check);
        }
        let live=desktop::status();
        let building=live.profile_maps.iter().find(|p|matches!(p.status,MapStatus::Building{..}));
        let map=building.map(|m|&m.status).or_else(||live.profile_maps.iter().find(|p|p.game==game.kind).map(|p|&p.status)).unwrap_or(&live.map);
        if let MapStatus::Building{done,stage}=map {
            let phase=match stage {MapStage::Reading=>"Reading game data", MapStage::Drawing=>"Drawing roads",
                MapStage::Tiles=>"Creating map tiles",MapStage::Saving=>"Saving the map"};
            return page("Preparing your map","You can minimize AtlasPlay while it works. Keep the game closed until the map is ready.",
                phase,"Progress updates automatically. Closing AtlasPlay interrupts this build.","Minimize AtlasPlay",
                (done.clamp(0.0,1.0)*100.0).floor() as i32, (flags&SETTINGS)|BUILDING,Minimize);
        }
        if outdated {
            return page("Refresh your game files","Update the dashboard plugin to enable MAN TGX and other compatible in-dash GPS screens.",
                "Game integration update","Close the game before continuing. AtlasPlay keeps compatible saved maps.","Check game files",-1,flags,Check);
        }
        let title="Your dashboard";
        let intro="Keep AtlasPlay running while you drive. You can minimize this window and return at any time.";
        if let Some(error)=live.error.as_ref() {return page(title,intro,"Truck display unavailable",error,"Minimize AtlasPlay",-1,flags|WARN,Minimize);}
        if live.game_connected {
            let detail=if live.truck_supported==Some(false) {"No compatible screen detected. Fit an interior with a working GPS or use the AtlasPlay tablet."}else{"Switch on the ignition to use AtlasPlay in the cab."};
            return page(title,intro,"Game connected",detail,"Minimize AtlasPlay",100,flags|GOOD,Minimize);
        }
        match map {
            MapStatus::Ready=>page("Ready to drive",intro,"Map ready","Choose a cab with a built-in GPS or the AtlasPlay tablet, then turn on the ignition.","Minimize AtlasPlay",100,flags|GOOD,Minimize),
            MapStatus::Failed{error}=>page(title,intro,"Map preparation failed",error,"Retry map",-1,flags|WARN,RetryMap),
            MapStatus::WaitingForMemory{..}=>page(title,intro,"Waiting for memory","Close unused apps. Map preparation will resume automatically.","Minimize AtlasPlay",-1,flags,Minimize),
            MapStatus::WaitingForGame{..}=>page(title,intro,"Waiting for game to close","Exit the game to allow AtlasPlay to build your map.","Minimize AtlasPlay",-1,flags,Minimize),
            MapStatus::NotAllowed=>page(title,intro,"Dashboard installed","The active map is unsupported. Choose a compatible game profile.","Minimize AtlasPlay",-1,flags,Minimize),
            _=>page(title,intro,"Dashboard installed","Waiting for map information. If you have no profile yet, create one in your game.","Minimize AtlasPlay",-1,flags,Minimize),
        }
    }
}

fn software_page(updates:&Updates)->Option<Page> {
    let source=SOFTWARE|BACK;
    let (title,intro,status,detail,cta,percent,flags)=match updates.panel {
        Panel::Closed=>return None,
        Panel::Offer=>{
            let release=updates.release.as_ref()?;
            ("Update available","A new version of AtlasPlay is ready on GitHub.",
                format!("AtlasPlay {}  ·  {:.1} MB",release.name,release.bytes as f64/1_000_000.),
                "Close ETS2 and ATS first. AtlasPlay will download, verify, install and restart. Your settings and maps stay in place.",
                "Update",-1,source|GOOD|LATER)
        }
        Panel::Download(n)=>("Updating AtlasPlay","Keep your game closed until AtlasPlay restarts.",
            if n==100{"Verifying installer".to_owned()}else{"Downloading installer".to_owned()},
            "AtlasPlay checks the file size, SHA-256 digest and Windows version before starting setup.",
            "Updating...",n as i32,source|BUSY),
        Panel::Error(why)=>("Update paused","Your current installation is unchanged.",
            "Could not complete the update".into(),why,"Check again",-1,source|WARN|RETURN),
        Panel::Current=>("You're up to date","AtlasPlay checked the latest stable release on GitHub.",
            "No newer version available".into(),"AtlasPlay will check again automatically.","Back to dashboard",100,SOFTWARE|GOOD),
    };
    Some(Page{title,intro,status,detail:detail.into(),cta,percent,flags})
}

pub fn start(app: &AppHandle) {
    let app=app.clone();
    std::thread::spawn(move || {
        let root=app.path().resource_dir().unwrap_or_default();
        let image=wide(&root.join("ui/wallpapers/scania.dark.png").to_string_lossy());
        // SAFETY: the only native launcher is initialized here. All subsequent calls stay on this thread.
        if unsafe{atlas_window(image.as_ptr(),wide(update::VERSION).as_ptr())}==0 {
            log!("AtlasPlay: could not create the native setup window");
            // SAFETY: constant, zero-terminated strings and no parent.
            unsafe {let _=MessageBoxW(None,w!("Could not open AtlasPlay. See Documents\\AtlasPlay\\logs\\app.log."),w!("AtlasPlay"),MB_OK|MB_ICONERROR);}
            app.exit(1);return;
        }
        log!("AtlasPlay: native setup window ready");
        let mut ui=Launcher{games:vec![],index:0,installed:vec![],upgrade:vec![],finished:false,mode:Mode::Scan,detail:String::new(),worker:None};
        let mut updates=Updates::new(app.path().app_local_data_dir().ok().map(|d|d.join("updates")));
        ui.begin(&app,Mode::Scan,false);
        loop {
            ui.update(&app);
            let (dashboard,action)=ui.view();
            let can_show=ui.mode==Mode::Home && ui.worker.is_none() && (dashboard.flags&BUILDING)==0;
            if updates.tick(can_show){break}
            let software=if ui.worker.is_none(){software_page(&updates)}else{None};
            let page=software.as_ref().unwrap_or(&dashboard);
            // SAFETY: only this UI thread changes the launcher button.
            unsafe{atlas_update_button(updates.button())}
            page.draw(ui.game());
            // SAFETY: this thread owns the window and pumps messages until the user closes it.
            let event=unsafe{atlas_event()};
            if event<0 { break; }
            if matches!(event, DONATE | STAR) {
                let site = if event == DONATE {
                    westplay_host::project::Link::Donate
                } else {
                    westplay_host::project::Link::Star
                };
                crate::open_project_link(site);
                continue;
            }
            if event==4 {
                if let Some(path)=westplay_host::log::place(){
                    let editor=std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(||PathBuf::from(r"C:\Windows")).join("System32").join("notepad.exe");
                    let _=std::process::Command::new(editor).arg(path).spawn();
                }
            }
            if ui.worker.is_some(){continue;}
            if software.is_some(){
                match event {1=>updates.primary(),6=>updates.dismiss(),_=>{}}
                continue
            }
            if event==7 {updates.open();continue}
            if westplay_host::take_wallpaper_request(){import_photo(&app);continue;}
            match event {
                1=>match action {
                    Action::Browse=>ui.browse(false),
                    Action::Check=>ui.begin(&app,Mode::Check,false),
                    Action::Install(admin)=>ui.begin(&app,Mode::Installing,admin),
                    Action::Remove(admin)=>ui.begin(&app,Mode::Removing,admin),
                    // SAFETY: the current thread owns the live native window.
                    Action::Minimize=>unsafe{atlas_minimize()},
                    Action::RetryMap=>prepare_maps_again(None,app.state()),
                    Action::Home=>ui.begin(&app,Mode::Scan,false),
                    Action::None=>{}
                },
                2=>ui.browse(true),
                3 if page.flags&SETTINGS!=0=>preferences(&app),
                5 if page.flags&REMOVE!=0=>ui.mode=Mode::VerifyRemoval,
                6=>ui.mode=Mode::Home,
                _=>{}
            }
        }
        // SAFETY: shutdown once after the event loop ends on its owning thread.
        unsafe{atlas_finish();}
        app.exit(0);
    });
}

unsafe extern "C" { fn atlas_preferences(values:*mut i32,tab:*mut i32)->i32; }

const BASS:westplay_host::speakers::Equalizer=westplay_host::speakers::Equalizer{bass:6,mid:-2,treble:1};

fn import_photo(app:&AppHandle)->bool{
    let custom=app.state::<crate::customize::Customize>();
    // SAFETY: the launcher owns this thread and its window remains valid through the modal picker.
    let owner=unsafe{atlas_restore();atlas_hwnd()};
    let files=pick::files_on_ui_thread(owner,"Choose your AtlasPlay wallpaper","Pictures",&crate::customize::WALLPAPER_TYPES);
    if files.is_empty(){return false;}
    let apply=||->Result<String,String>{
        let added=westplay_host::customize::add_wallpapers(&custom.dir,&files).map_err(|e|e.to_string())?;
        let Some(first)=added.added.first() else {
            return Err(added.problems.first().map(|p|format!("Could not import {} ({})",p.file,p.reason)).unwrap_or_else(||"No compatible image selected.".into()))
        };
        let id=westplay_host::customize::list(&custom.dir).wallpapers.into_iter()
            .find(|w|w.name==*first).ok_or("The photo was copied but could not be listed.")?.id;
        custom.changed();
        let mut settings=app.state::<crate::SettingsStore>().shared.get();
        settings.look.fixed_wallpaper=true;
        settings.look.wallpaper=Some(id);
        crate::update_settings(settings,app.state(),app.clone())?;
        Ok(format!("Applied {first}. Imported {} image set(s), skipped {}. Choose Automatic under Truck wallpapers to follow the truck again.",added.added.len(),added.problems.len()))
    };
    let outcome=apply();
    let success=outcome.is_ok();
    let words=wide(&outcome.unwrap_or_else(|e|e));
    // SAFETY: both strings last for this call.
    unsafe {let _=MessageBoxW(None,windows::core::PCWSTR(words.as_ptr()),w!("AtlasPlay Wallpapers"),MB_OK);}
    success
}

fn preferences(app:&AppHandle) {
    use westplay_host::settings::{InteractionMode,KeyCode,IconStyle,TruckStrip,LanguageCode,CoachSpeakers,Sensitivity};
    let store=app.state::<crate::SettingsStore>();
    let old=store.shared.get();
    let keys=&old.keybinds;
    let languages=["","en_us","fr_fr","de_de","es_es"];
    let mut v=[
        old.look.glass as i32,(!old.look.clock_disabled) as i32,(!old.look.fixed_wallpaper) as i32,
        (old.screen.truck_strip==TruckStrip::Auto) as i32,
        match old.look.icon_style {IconStyle::Auto=>0,IconStyle::Light=>1,IconStyle::Dark=>2},0,
        (old.interaction.mode==InteractionMode::Toggle) as i32,(old.interaction.sensitivity.get()*100.).round() as i32,
        old.interaction.key.virtual_key() as i32,old.map.fast as i32,old.graphics.gpu.is_some() as i32,
        languages.iter().position(|s|*s==old.language.as_ref().map_or("",LanguageCode::as_str)).unwrap_or(5) as i32,
        keys.volume_up.key.virtual_key() as i32,keys.volume_down.key.virtual_key() as i32,keys.play_pause.key.virtual_key() as i32,
        keys.brightness_down.key.virtual_key() as i32,keys.brightness_up.key.virtual_key() as i32,
        0,0,0,0,old.look.auto_sidebar as i32,if !old.sound.custom{0}else if old.sound.equalizer==BASS{2}else{1},(old.sound.coach==CoachSpeakers::Passengers) as i32
    ];
    let mut before=v;
    let mut tab=0;
    let message=|text:&str| {
        let words=wide(text);
        // SAFETY: terminated UTF-16 strings live through the call.
        unsafe { let _=MessageBoxW(None,windows::core::PCWSTR(words.as_ptr()),w!("AtlasPlay Settings"),MB_OK); }
    };
    loop {
        // SAFETY: 24 values and a valid tab index, borrowed synchronously on the launcher thread.
        let action=unsafe { atlas_preferences(v.as_mut_ptr(),&mut tab) };
        match action {
            1=> {
                // Merge only edits so live cabin changes made while this window was open are preserved.
                let mut s=store.shared.get();
                if v[0]!=before[0]{s.look.glass=v[0]!=0;}
                if v[1]!=before[1]{s.look.clock_disabled=v[1]==0;}
                if v[2]!=before[2]{s.look.fixed_wallpaper=v[2]==0;}
                if v[3]!=before[3]{s.screen.truck_strip=if v[3]!=0{TruckStrip::Auto}else{TruckStrip::Off};}
                if v[4]!=before[4]{s.look.icon_style=match v[4]{1=>IconStyle::Light,2=>IconStyle::Dark,_=>IconStyle::Auto};}
                if v[6]!=before[6]{s.interaction.mode=if v[6]!=0{InteractionMode::Toggle}else{InteractionMode::Hold};}
                if v[7]!=before[7]{s.interaction.sensitivity=Sensitivity::new(v[7] as f32/100.);}
                s.interaction.key=KeyCode::new(v[8] as u32).unwrap_or(old.interaction.key);
                s.map.fast=v[9]!=0;
                s.map.roads=false;
                s.map.buildings=false;
                if v[10]==0{s.graphics.gpu=None;}
                if v[11]!=before[11]{s.language=languages.get(v[11] as usize).filter(|x|!x.is_empty()).and_then(|x|LanguageCode::new(x));}
                let k=&mut s.keybinds;
                for (index,binding) in [&mut k.volume_up,&mut k.volume_down,&mut k.play_pause,&mut k.brightness_down,&mut k.brightness_up].into_iter().enumerate(){
                    if let Some(key)=KeyCode::new(v[12+index] as u32){binding.key=key;}
                }
                if v[17]!=0{s.keybinds=Default::default();}
                if v[21]!=before[21]{s.look.auto_sidebar=v[21]!=0;}
                if v[22]!=before[22]{
                    s.sound.custom=v[22]!=0;
                    if v[22]==2{s.sound.equalizer=BASS;}
                }
                s.sound.coach=if v[23]!=0{CoachSpeakers::Passengers}else{CoachSpeakers::Driver};
                match crate::update_settings(s,app.state(),app.clone()){
                    Ok(_)=>{log!("AtlasPlay: saved native preferences");return;}
                    Err(err)=>message(&err)
                }
            }
            5=>if import_photo(app){v[2]=0;before[2]=0;},
            18=>westplay_host::browser::open("https://www.netflix.com/"),
            19..=20|29..=30=>{
                let accounts=app.state::<crate::Accounts>();
                let req=if action>=28{crate::AccountAction::SignOut}else{crate::AccountAction::SignIn};
                match action%10 {
                    9=>accounts.0.spotify.request(req),
                    _=>accounts.0.apple_music.request(req)
                }
            }
            -2=>{message("Could not create the Windows settings panel.");return;}
            _=>return
        }
    }
}
