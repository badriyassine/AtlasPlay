// AtlasPlay / Win32. All calls, window messages and GDI objects belong to the UI thread.
#define UNICODE
#define _UNICODE
#define WIN32_LEAN_AND_MEAN
#define _WIN32_WINNT 0x0a00
#include <windows.h>
#include <windowsx.h>
#include <wchar.h>
#include <stdint.h>

typedef struct { UINT version; void *debug; BOOL noThread, noCodec; } GdiStart;
int WINAPI GdiplusStartup(ULONG_PTR*,const GdiStart*,void*);
void WINAPI GdiplusShutdown(ULONG_PTR);
int WINAPI GdipLoadImageFromFile(const WCHAR*,void**);
int WINAPI GdipGetImageWidth(void*,UINT*);
int WINAPI GdipGetImageHeight(void*,UINT*);
int WINAPI GdipCreateFromHDC(HDC,void**);
int WINAPI GdipSetInterpolationMode(void*,int);
int WINAPI GdipDrawImageRectRectI(void*,void*,int,int,int,int,int,int,int,int,int,void*,void*,void*);
int WINAPI GdipDisposeImage(void*);
int WINAPI GdipDeleteGraphics(void*);

enum { WIDTH=920, HEIGHT=548, HERO=365, R=408, CW=469 };
enum { BUSY=1, SETTINGS=2, REMOVE=4, WARN=8, GOOD=16, BUILDING=32, UPDATES=128, LATER=256, RETURN=512 };
enum { PRIMARY=1, GAME=2, PREF=3, LOGFILE=4, MANAGE=5, BACK=6, CHECKAPP=7, DONATE=8, STAR=9, BUTTON_LAST=STAR };
#define BG RGB(13,25,43)
#define WHITE RGB(248,250,255)
#define GREY RGB(174,191,213)
#define AMBER RGB(255,189,118)
#define LINE RGB(41,58,81)
#define FAINT RGB(126,149,178)
#define MINT RGB(108,222,186)
#define ROSE RGB(255,148,126)
static struct {
 HWND win,buttons[BUTTON_LAST+1]; HICON logo;
 HFONT small,body,medium,bold,heading,wordmark;
 HDC photo; HBITMAP bitmap,original;
 int scale,flags,action,percent,animate,check;
 WCHAR version[32],title[130],lead[350],game[190],path[1024],status[140],desc[640],cta[140];
} ui;

static int s(int x) {return MulDiv(x,ui.scale,1000);}
static RECT box(int x,int y,int w,int h) {RECT b={s(x),s(y),s(x+w),s(y+h)};return b;}
static HFONT font(int size,int weight){
 return CreateFontW(-s(size),0,0,0,weight,0,0,0,DEFAULT_CHARSET,OUT_DEFAULT_PRECIS,
                    CLIP_DEFAULT_PRECIS,CLEARTYPE_QUALITY,DEFAULT_PITCH,L"Segoe UI");
}
static void fill(HDC dc,RECT area,COLORREF color){
 SetDCBrushColor(dc,color); FillRect(dc,&area,(HBRUSH)GetStockObject(DC_BRUSH));
}
static void rounded(HDC dc,RECT r,int rad,COLORREF color){
 HGDIOBJ old=SelectObject(dc,GetStockObject(DC_BRUSH)),pen=SelectObject(dc,GetStockObject(NULL_PEN));
 SetDCBrushColor(dc,color);RoundRect(dc,r.left,r.top,r.right+1,r.bottom+1,s(rad*2),s(rad*2));
 SelectObject(dc,pen);SelectObject(dc,old);
}
static void label(HDC dc,RECT r,HFONT f,COLORREF color,const WCHAR* text,UINT style){
 HGDIOBJ old=SelectObject(dc,f);SetBkMode(dc,TRANSPARENT);SetTextColor(dc,color);
 DrawTextW(dc,text,-1,&r,style|DT_NOPREFIX);SelectObject(dc,old);
}
#define SINGLE (DT_SINGLELINE|DT_VCENTER|DT_END_ELLIPSIS)
#define MULTI (DT_WORDBREAK|DT_END_ELLIPSIS|DT_EDITCONTROL)
static void photo(const WCHAR* path){
 HDC screen=GetDC(ui.win);int w=s(HERO),h=s(HEIGHT);
 ui.photo=CreateCompatibleDC(screen);ui.bitmap=CreateCompatibleBitmap(screen,w,h);
 ui.original=(HBITMAP)SelectObject(ui.photo,ui.bitmap);ReleaseDC(ui.win,screen);
 fill(ui.photo,box(0,0,HERO,HEIGHT),RGB(21,41,68));
 ULONG_PTR token=0;GdiStart input={1,0,0,0};
 if(!GdiplusStartup(&token,&input,NULL)){
  void *im=NULL,*g=NULL;
  if(!GdipLoadImageFromFile(path,&im)){
   UINT iw=0,ih=0;GdipGetImageWidth(im,&iw);GdipGetImageHeight(im,&ih);
   if(iw && ih && !GdipCreateFromHDC(ui.photo,&g)){
    int crop=MulDiv((int)ih,HERO,HEIGHT),x=MulDiv(iw,735,1000)-crop/2;
    if(x+crop>(int)iw)x=iw-crop;
    if(x<0)x=0;
    GdipSetInterpolationMode(g,7);
    GdipDrawImageRectRectI(g,im,0,0,w,h,x,0,crop,ih,2,NULL,NULL,NULL);
    GdipDeleteGraphics(g);
   }
   GdipDisposeImage(im);
  }
  GdiplusShutdown(token);
 }
 // Fade the top and bottom edges, leaving the truck cab in full colour.
 HDC layer=CreateCompatibleDC(ui.photo);HBITMAP tile=CreateCompatibleBitmap(ui.photo,1,1);
 HGDIOBJ prev=SelectObject(layer,tile);RECT one={0,0,1,1};fill(layer,one,RGB(6,18,36));
 for(int y=0;y<h;y++){
  int a=y<s(155)? 225*(s(155)-y)/s(155) : y>h-s(228)? 248*(y-h+s(228))/s(228) : 0;
  if(a>0){ BLENDFUNCTION b={AC_SRC_OVER,0,(BYTE)a,0};AlphaBlend(ui.photo,0,y,w,1,layer,0,0,1,1,b); }
 }
 SelectObject(layer,prev);DeleteObject(tile);DeleteDC(layer);
 DrawIconEx(ui.photo,s(26),s(26),ui.logo,s(44),s(44),0,NULL,DI_NORMAL);
 label(ui.photo,box(81,24,260,46),ui.wordmark,WHITE,L"AtlasPlay",SINGLE);
 // A quiet footer on the photo keeps optional links separate from setup.
 label(ui.photo,box(30,396,305,28),ui.bold,WHITE,L"Love AtlasPlay?",SINGLE);
 label(ui.photo,box(30,492,210,25),ui.small,WHITE,L"ETS2    /    ATS",SINGLE);
 label(ui.photo,box(230,492,105,25),ui.small,GREY,ui.version,SINGLE|DT_RIGHT);
}
static void draw(HDC dc){
 fill(dc,box(HERO,0,WIDTH-HERO,HEIGHT),BG);
 BitBlt(dc,0,0,s(HERO),s(HEIGHT),ui.photo,0,0,SRCCOPY);
 label(dc,box(R,30,CW,20),ui.small,AMBER,(ui.flags&UPDATES)?L"ATLASPLAY   /   SOFTWARE UPDATE":L"TRUCK  DASHBOARD",SINGLE);
 label(dc,box(R-1,55,CW+2,48),ui.heading,WHITE,ui.title,SINGLE);
 label(dc,box(R,111,CW,49),ui.body,GREY,ui.lead,MULTI);
 rounded(dc,box(R,168,CW,88),13,LINE);
 rounded(dc,box(R+1,169,CW-2,86),12,RGB(21,37,60));
 label(dc,box(R+18,181,(ui.flags&UPDATES)?CW-36:327,29),ui.bold,WHITE,ui.game,SINGLE);
 label(dc,box(R+18,213,CW-36,25),ui.medium,GREY,ui.path,DT_SINGLELINE|DT_VCENTER|DT_PATH_ELLIPSIS);
 COLORREF accent=(ui.flags&WARN)?ROSE:(ui.flags&GOOD)?MINT:AMBER;
 rounded(dc,box(R,291,8,8),4,accent);
 label(dc,box(R+17,280,CW-91,29),ui.bold,WHITE,ui.status,SINGLE);
 if(ui.percent>=0){
  WCHAR value[16];wsprintfW(value,L"%d%%",ui.percent);
  label(dc,box(R+CW-78,280,78,29),ui.bold,accent,value,SINGLE|DT_RIGHT);
 }
 rounded(dc,box(R,321,CW,6),3,LINE);
 if(ui.percent>0)rounded(dc,box(R,321,MulDiv(CW,ui.percent,100),6),3,accent);
 if(ui.percent==-2)rounded(dc,box(R+ui.animate,321,92,6),3,accent);
 label(dc,box(R,341,CW,60),ui.body,(ui.flags&WARN)?ROSE:GREY,ui.desc,MULTI);
 fill(dc,box(R,481,CW,1),LINE);
}
static void button(const DRAWITEMSTRUCT* b){
 RECT r=b->rcItem;int id=b->CtlID;
 BOOL off=(b->itemState&ODS_DISABLED)!=0, down=(b->itemState&ODS_SELECTED)!=0;
 COLORREF fg=off?FAINT:GREY;
 fill(b->hDC,r,id==GAME?RGB(21,37,60):BG);
 if(id==DONATE || id==STAR){
  // Restore the exact background at all four corners before drawing the rounded links.
  POINT pos={0,0};MapWindowPoints(b->hwndItem,ui.win,&pos,1);
  BitBlt(b->hDC,0,0,r.right,r.bottom,ui.photo,pos.x,pos.y,SRCCOPY);
  fg=off?FAINT:id==DONATE?AMBER:WHITE;
  rounded(b->hDC,r,10,off?LINE:id==DONATE?RGB(197,145,91):RGB(113,137,166));
  RECT inside=r;InflateRect(&inside,-max(1,s(1)),-max(1,s(1)));
  rounded(b->hDC,inside,9,down?RGB(47,66,92):RGB(14,30,51));
 }else if(id==PRIMARY){
  fg=off?GREY:BG;rounded(b->hDC,r,11,off?LINE:(down?RGB(227,156,91):AMBER));
 }else if(id==CHECKAPP){
  fg=off?FAINT:ui.check==2?MINT:AMBER;
  if(down)rounded(b->hDC,r,8,LINE);
 }else if(id==GAME){
  fg=off?FAINT:WHITE;rounded(b->hDC,r,8,down?LINE:RGB(42,63,90));
 }else if(down)fg=AMBER;
 WCHAR text[144];GetWindowTextW(b->hwndItem,text,144);
 label(b->hDC,r,id==PRIMARY?ui.bold:ui.medium,fg,text,SINGLE|DT_CENTER);
 if(b->itemState&ODS_FOCUS){InflateRect(&r,-s(5),-s(4));DrawFocusRect(b->hDC,&r);}
}
static LRESULT CALLBACK handler(HWND h,UINT m,WPARAM w,LPARAM l){
 switch(m){
 case WM_ERASEBKGND:return 1;
 case WM_COMMAND:
  if(HIWORD(w)==BN_CLICKED && LOWORD(w)>=1 && LOWORD(w)<=BUTTON_LAST)ui.action=LOWORD(w);
  return 0;
 case WM_DRAWITEM:button((DRAWITEMSTRUCT*)l);return TRUE;
 case WM_PAINT:{
  PAINTSTRUCT ps;HDC screen=BeginPaint(h,&ps);RECT r;GetClientRect(h,&r);
  HDC dc=CreateCompatibleDC(screen);HBITMAP bm=CreateCompatibleBitmap(screen,r.right,r.bottom);
  HGDIOBJ old=SelectObject(dc,bm);draw(dc);
  BitBlt(screen,0,0,r.right,r.bottom,dc,0,0,SRCCOPY);
  SelectObject(dc,old);DeleteObject(bm);DeleteDC(dc);EndPaint(h,&ps);return 0;
 }
 case WM_CLOSE:
  if(ui.flags&BUSY){ShowWindow(h,SW_MINIMIZE);return 0;}
  if((ui.flags&BUILDING) && MessageBoxW(h,L"Closing AtlasPlay stops this map build. Exit anyway?",L"AtlasPlay",
      MB_YESNO|MB_ICONWARNING|MB_DEFBUTTON2)!=IDYES)return 0;
  ui.action=-1;return 0;
 case WM_TIMER:
  if(ui.percent==-2 && !IsIconic(h)){
   ui.animate=(ui.animate+18)%(CW-92);RECT bar=box(R,321,CW,6);InvalidateRect(h,&bar,FALSE);
  }
  ui.action=10;return 0;
 }
 return DefWindowProcW(h,m,w,l);
}
static HWND add(int id,int x,int y,int w,int h,const WCHAR* name){
 ui.buttons[id]=CreateWindowExW(0,L"BUTTON",name,WS_VISIBLE|WS_CHILD|WS_TABSTOP|BS_OWNERDRAW,
    s(x),s(y),s(w),s(h),ui.win,(HMENU)(INT_PTR)id,GetModuleHandleW(NULL),NULL);
 return ui.buttons[id];
}
int atlas_window(const WCHAR *path,const WCHAR *version){
 lstrcpynW(ui.version,version,32);
 HINSTANCE inst=GetModuleHandleW(NULL);
 ui.logo=(HICON)LoadImageW(inst,MAKEINTRESOURCEW(32512),IMAGE_ICON,256,256,LR_SHARED);
 if(!ui.logo)ui.logo=LoadIconW(inst,MAKEINTRESOURCEW(32512));
 WNDCLASSEXW wc={0};wc.cbSize=sizeof(wc);wc.hInstance=inst;wc.lpfnWndProc=handler;
 wc.hCursor=LoadCursorW(NULL,IDC_ARROW);wc.lpszClassName=L"AtlasPlaySetupWindow";
 wc.hIcon=ui.logo;wc.hIconSm=LoadIconW(inst,MAKEINTRESOURCEW(32512));
 if(!RegisterClassExW(&wc))return 0;
 RECT work;SystemParametersInfoW(SPI_GETWORKAREA,0,&work,0);
 ui.scale=MulDiv(GetDpiForSystem(),1000,96);
 int limit=min((work.right-work.left-32)*1000/WIDTH,(work.bottom-work.top-68)*1000/HEIGHT);
 ui.scale=max(600,min(ui.scale,limit));
 DWORD style=WS_CAPTION|WS_SYSMENU|WS_MINIMIZEBOX|WS_CLIPCHILDREN;
 RECT r=box(0,0,WIDTH,HEIGHT);AdjustWindowRectExForDpi(&r,style,FALSE,0,GetDpiForSystem());
 int w=r.right-r.left,h=r.bottom-r.top;
 ui.win=CreateWindowExW(WS_EX_APPWINDOW,wc.lpszClassName,L"AtlasPlay",style,
   work.left+(work.right-work.left-w)/2,work.top+(work.bottom-work.top-h)/2,w,h,NULL,NULL,inst,NULL);
 if(!ui.win)return 0;
 ui.small=font(13,650);ui.medium=font(14,500);ui.body=font(16,400);
 ui.bold=font(17,600);ui.heading=font(32,700);ui.wordmark=font(26,700);
 photo(path);ui.percent=-1;
 add(PRIMARY,R,411,CW,49,L"");add(GAME,R+CW-111,179,95,32,L"Change");
 add(PREF,R-7,493,78,37,L"Settings");add(LOGFILE,R+76,493,92,37,L"Open log");
 add(MANAGE,R+CW-153,493,160,37,L"Remove integration");
 add(BACK,R+CW-91,493,98,37,L"Cancel");
 add(CHECKAPP,R+CW-178,20,183,35,L"Check for updates");
 add(DONATE,30,433,121,40,L"Donate");
 add(STAR,161,433,174,40,L"Star on GitHub");
 SetTimer(ui.win,1,160,NULL);
 return 1;
}
void atlas_update_button(int phase){
 if(ui.check==phase)return;
 ui.check=phase;
 SetWindowTextW(ui.buttons[CHECKAPP], phase==2?L"Update available":phase==1?L"Checking...":L"Check for updates");
 EnableWindow(ui.buttons[CHECKAPP],phase!=1 && !(ui.flags&BUSY));
 InvalidateRect(ui.buttons[CHECKAPP],NULL,FALSE);
 if(phase==2 && IsIconic(ui.win)){
  FLASHWINFO flash={sizeof(FLASHWINFO),ui.win,FLASHW_TRAY,2,0};
  FlashWindowEx(&flash);
 }
}
void atlas_present(const WCHAR **fields,int percent,int flags){
 int changed=ui.flags!=flags||ui.percent!=percent;
 #define COPY(to,i) if(wcscmp(ui.to,fields[i])){lstrcpynW(ui.to,fields[i],(int)(sizeof(ui.to)/sizeof(WCHAR)));changed=1;}
 COPY(title,0) COPY(lead,1) COPY(game,2) COPY(path,3) COPY(status,4) COPY(desc,5) COPY(cta,6)
 #undef COPY
 if(!changed)return;
 int offer=(flags&LATER) && !(ui.flags&LATER);
 ui.flags=flags;ui.percent=percent;
 ShowWindow(ui.buttons[CHECKAPP],(flags&(UPDATES|64))?SW_HIDE:SW_SHOWNA);
 EnableWindow(ui.buttons[CHECKAPP],ui.check!=1 && !(flags&BUSY));
 ShowWindow(ui.buttons[GAME],(flags&UPDATES)?SW_HIDE:SW_SHOWNA);
 ShowWindow(ui.buttons[PREF],(flags&UPDATES)?SW_HIDE:SW_SHOWNA);
 SetWindowTextW(ui.buttons[BACK],(flags&LATER)?L"Later":(flags&RETURN)?L"Back":L"Cancel");
 SetWindowTextW(ui.buttons[PRIMARY],ui.cta);
 EnableWindow(ui.buttons[PRIMARY],!(flags&BUSY));
 EnableWindow(ui.buttons[DONATE],!(flags&BUSY));
 EnableWindow(ui.buttons[STAR],!(flags&BUSY));
 EnableWindow(ui.buttons[GAME],!(flags&BUSY) && !(flags&64));
 EnableWindow(ui.buttons[PREF],(flags&SETTINGS) && !(flags&BUSY));
 ShowWindow(ui.buttons[MANAGE],(flags&REMOVE) && !(flags&64) && !(flags&BUSY)?SW_SHOWNA:SW_HIDE);
 ShowWindow(ui.buttons[BACK],(flags&64) && (!(flags&BUSY)||(flags&UPDATES))?SW_SHOWNA:SW_HIDE);
 if(offer && GetForegroundWindow()==ui.win)SetFocus(ui.buttons[BACK]);
 InvalidateRect(ui.win,NULL,FALSE);
 for(int i=1;i<=BUTTON_LAST;i++) InvalidateRect(ui.buttons[i],NULL,FALSE);
 if(!IsWindowVisible(ui.win)){ShowWindow(ui.win,SW_SHOWNORMAL);UpdateWindow(ui.win);SetForegroundWindow(ui.win);}
}
int atlas_event(void){
 MSG msg;ui.action=0;
 while(ui.action==0){
  if(GetMessageW(&msg,NULL,0,0)<=0)return -1;
  if(msg.message==WM_KEYDOWN && msg.wParam==VK_RETURN){
   HWND b=GetFocus();if(!b||!IsChild(ui.win,b))b=ui.buttons[PRIMARY];
   if(IsWindowEnabled(b)){SendMessageW(b,BM_CLICK,0,0);}
   continue;
  }
  if(!IsDialogMessageW(ui.win,&msg)){TranslateMessage(&msg);DispatchMessageW(&msg);}
 }
 return ui.action;
}
int atlas_choose(const WCHAR **items,int n){
 HMENU menu=CreatePopupMenu();
 for(int i=0;i<n;i++) AppendMenuW(menu,MF_STRING,100+i,items[i]);
 if(n)AppendMenuW(menu,MF_SEPARATOR,0,NULL);
 AppendMenuW(menu,MF_STRING,50,L"Browse for a game folder...");
 RECT r;GetWindowRect(ui.buttons[GAME],&r);
 int id=TrackPopupMenu(menu,TPM_RETURNCMD|TPM_RIGHTALIGN,r.right,r.bottom,0,ui.win,NULL);
 DestroyMenu(menu);return id;
}
intptr_t atlas_hwnd(void){return (intptr_t)ui.win;}
void atlas_minimize(void){ShowWindow(ui.win,SW_MINIMIZE);}
void atlas_finish(void){
 KillTimer(ui.win,1);DestroyWindow(ui.win);SelectObject(ui.photo,ui.original);DeleteObject(ui.bitmap);
 DeleteDC(ui.photo);DeleteObject(ui.small);DeleteObject(ui.medium);DeleteObject(ui.body);DeleteObject(ui.bold);
 DeleteObject(ui.heading);DeleteObject(ui.wordmark);
}

// Settings live entirely on the launcher's Win32 thread. No desktop browser, timers or GPU surface.
enum { TAB=150, ROW=160, SAVE=171, CANCEL=172, PREF_W=794, PREF_H=512 };
static struct { int page,done,capture,*v; HWND controls[6]; } pref;
static const WCHAR *sections[]={L"Display",L"Driving",L"Shortcuts",L"Media"};
static const WCHAR *titles[]={
 L"Glass theme",L"Always-on clock",L"Truck wallpapers",L"Vehicle bar",L"Icon appearance",L"Add wallpapers",
 L"Interaction mode",L"Cursor speed",L"Interaction key",L"Map preparation",L"Graphics adapter",L"Cab language",
 L"Volume up",L"Volume down",L"Play or pause",L"Brightness down",L"Brightness up",L"Restore shortcuts",
 L"Netflix on PC",L"Spotify",L"Apple Music",L"Left sidebar",L"Equalizer",L"Coach audio"
};
static const WCHAR *hints[]={
 L"Turn off blur and reflections to reduce GPU use.",L"Show local PC time after 30 seconds of inactivity.",L"Match the current model or keep a fixed picture.",L"Keep the truck's own status strip where available.",L"Follow the display or choose a fixed style.",L"Import a photo and use it immediately.",
 L"Hold the key or press once to use the screen.",L"Adjust how far the pointer moves in the cab.",L"Select this button, then press a key. Esc cancels.",L"2D navigation only. Eco uses fewer build resources.",L"Automatic selection takes effect on restart.",L"Choose the language of the dashboard.",
 L"Press a key to reassign it.",L"Press a key to reassign it.",L"Press a key to reassign it.",L"Press a key to reassign it.",L"Press a key to reassign it.",L"Return the five media and brightness keys to defaults.",
 L"Open Netflix in your default desktop browser.",L"Manage the Spotify account.",L"Manage the Apple Music account.",L"Show all the time or only while interacting.",L"Adjust custom bands in the cab's audio settings.",L"Choose where coach audio is heard."
};
static void prefRefresh(HWND win){
 static const WCHAR *values[][7]={
  {L"Off",L"On"},{L"Off",L"On"},{L"Fixed",L"Automatic"},{L"Hidden",L"Show"},
  {L"Auto",L"Light",L"Dark"},{L"Import..."},
  {L"Hold",L"Toggle"},{0},{0},{L"Eco",L"Fast"},{L"Automatic",L"Current"},{L"Game",L"English",L"Français",L"Deutsch",L"Español",L"Current"},
  {0},{0},{0},{0},{0},{L"Reset"},
  {L"Open"},{L"Account..."},{L"Account..."},{L"Fixed",L"Auto-hide"},{L"Flat",L"Custom",L"High bass"},{L"Driver",L"Passengers"}
 };
 for(int j=0;j<6;j++){
  int i=pref.page*6+j,n=pref.v[i];WCHAR str[128]={0};
  if(pref.capture==i)lstrcpyW(str,L"Press key...");
  else if(i==7)wsprintfW(str,L"%d%%",n);
  else if(i==8||(i>=12&&i<=16)){
   UINT scan=MapVirtualKeyW(n,MAPVK_VK_TO_VSC_EX);
   if(!GetKeyNameTextW(((scan&255)<<16)|((scan>255)?1<<24:0),str,120))wsprintfW(str,L"Key %d",n);
  } else if(i==17 && n)lstrcpyW(str,L"On save");
  else lstrcpynW(str,values[i][n],128);
  SetWindowTextW(pref.controls[j],str);
 }
 InvalidateRect(win,NULL,FALSE);
 RedrawWindow(win,NULL,NULL,RDW_INVALIDATE|RDW_ALLCHILDREN);
}
static LRESULT CALLBACK preferencesProc(HWND h,UINT m,WPARAM w,LPARAM l){
 switch(m){
 case WM_CLOSE:pref.done=-1;return 0;
 case WM_ERASEBKGND:return 1;
 case WM_PAINT:{
  PAINTSTRUCT ps;HDC dc=BeginPaint(h,&ps);fill(dc,box(0,0,PREF_W,PREF_H),BG);
  DrawIconEx(dc,s(29),s(28),ui.logo,s(41),s(41),0,NULL,DI_NORMAL);
  label(dc,box(77,28,128,40),ui.bold,WHITE,L"AtlasPlay",SINGLE);
  label(dc,box(227,27,383,44),ui.heading,WHITE,sections[pref.page],SINGLE);
  label(dc,box(551,31,210,35),ui.small,MINT,L"2D NAVIGATION",SINGLE|DT_RIGHT);
  fill(dc,box(201,27,1,456),LINE);
  for(int j=0;j<6;j++){
   int i=pref.page*6+j,y=83+j*59;
   label(dc,box(228,y,355,24),ui.bold,WHITE,titles[i],SINGLE);
   label(dc,box(228,y+23,384,22),ui.small,GREY,hints[i],SINGLE);
   fill(dc,box(228,y+51,532,1),LINE);
  }
  WCHAR caption[64];wsprintfW(caption,L"SETTINGS   /   %s",ui.version);
  label(dc,box(28,445,160,38),ui.small,FAINT,caption,SINGLE);
  EndPaint(h,&ps);return 0;
 }
 case WM_DRAWITEM:{
  const DRAWITEMSTRUCT *b=(void*)l;RECT r=b->rcItem;int id=b->CtlID;
  int selected=id==TAB+pref.page,save=id==SAVE;
  fill(b->hDC,r,BG);
  rounded(b->hDC,r,9,save?AMBER:selected?RGB(38,60,89):(id>=ROW&&id<ROW+6)?LINE:BG);
  WCHAR text[128];GetWindowTextW(b->hwndItem,text,128);
  label(b->hDC,r,ui.medium,save?BG:(selected||(b->itemState&ODS_SELECTED))?AMBER:WHITE,text,SINGLE|DT_CENTER);
  if(b->itemState&ODS_FOCUS){InflateRect(&r,-4,-4);DrawFocusRect(b->hDC,&r);}
  return TRUE;
 }
 case WM_COMMAND:{
  int id=LOWORD(w);if(HIWORD(w)!=BN_CLICKED)return 0;
  pref.capture=-1;
  if(id==SAVE)pref.done=1;
  else if(id==CANCEL||id==IDCANCEL)pref.done=-1;
  else if(id>=TAB&&id<TAB+4)pref.page=id-TAB;
  else if(id>=ROW&&id<ROW+6){
   int i=pref.page*6+id-ROW, *n=&pref.v[i];
   if(i==5||i==18)pref.done=i;
   else if(i>=19&&i<=20){
    int answer=MessageBoxW(h,L"Choose Yes to sign in or No to sign out. Cancel keeps your session.",titles[i],MB_YESNOCANCEL|MB_ICONQUESTION);
    if(answer!=IDCANCEL)pref.done=i+(answer==IDNO?10:0);
   }
   else if(i==8||(i>=12&&i<=16))pref.capture=i;
   else if(i==4||i==22)*n=(*n+1)%3;
   else if(i==7)*n=*n>=300?50:min(*n+25,300);
   else if(i==11)*n=(*n+1)%5;
   else if(i==10)*n=0;
   else *n=!*n;
  }
  prefRefresh(h);return 0;
 }
 }
 return DefWindowProcW(h,m,w,l);
}
static HWND optionButton(HWND h,int id,int x,int y,int width,int height,const WCHAR* text){
 return CreateWindowExW(0,L"BUTTON",text,WS_TABSTOP|WS_VISIBLE|WS_CHILD|BS_OWNERDRAW,s(x),s(y),s(width),s(height),h,(HMENU)(INT_PTR)id,GetModuleHandleW(NULL),NULL);
}
int atlas_preferences(int *values,int *tab){
 WNDCLASSEXW wc={0};wc.cbSize=sizeof(wc);wc.hInstance=GetModuleHandleW(NULL);wc.lpfnWndProc=preferencesProc;
 wc.hCursor=LoadCursorW(NULL,IDC_ARROW);wc.lpszClassName=L"AtlasPlayPreferences";wc.hIcon=ui.logo;
 if(!RegisterClassExW(&wc)&&GetLastError()!=ERROR_CLASS_ALREADY_EXISTS)return -2;
 pref.page=*tab;pref.done=0;pref.capture=-1;pref.v=values;
 RECT frame;GetWindowRect(ui.win,&frame);
 DWORD style=WS_CAPTION|WS_SYSMENU|WS_CLIPCHILDREN;
 RECT r=box(0,0,PREF_W,PREF_H);AdjustWindowRectExForDpi(&r,style,FALSE,0,GetDpiForSystem());
 HWND win=CreateWindowExW(WS_EX_CONTROLPARENT,wc.lpszClassName,L"AtlasPlay Settings",style,frame.left+s(58),frame.top+s(12),
  r.right-r.left,r.bottom-r.top,ui.win,NULL,wc.hInstance,NULL);
 if(!win)return -2;
 for(int j=0;j<4;j++)optionButton(win,TAB+j,25,91+52*j,151,43,sections[j]);
 for(int j=0;j<6;j++)pref.controls[j]=optionButton(win,ROW+j,615,87+59*j,145,36,L"");
 optionButton(win,CANCEL,497,449,98,40,L"Cancel");optionButton(win,SAVE,607,449,153,40,L"Save changes");
 prefRefresh(win);EnableWindow(ui.win,FALSE);ShowWindow(win,SW_SHOW);SetFocus(pref.controls[0]);
 MSG msg;
 while(!pref.done && GetMessageW(&msg,NULL,0,0)>0){
  if(msg.message==WM_KEYDOWN||msg.message==WM_SYSKEYDOWN){
   UINT key=(UINT)msg.wParam;
   if(pref.capture>=0){
    if(key==VK_SHIFT||key==VK_CONTROL||key==VK_MENU)key=MapVirtualKeyW(((msg.lParam>>16)&255)|((msg.lParam&(1<<24))?0xe000:0),MAPVK_VSC_TO_VK_EX);
    if(key!=VK_ESCAPE&&key>0&&key<255)pref.v[pref.capture]=(int)key;
    pref.capture=-1;prefRefresh(win);continue;
   }
   if(key==VK_ESCAPE){pref.done=-1;break;}
   if(key==VK_RETURN){SendMessageW(GetFocus(),BM_CLICK,0,0);continue;}
  }
  if(!IsDialogMessageW(win,&msg)){TranslateMessage(&msg);DispatchMessageW(&msg);}
 }
 *tab=pref.page;EnableWindow(ui.win,TRUE);DestroyWindow(win);SetForegroundWindow(ui.win);pref.v=NULL;return pref.done;
}

void atlas_restore(void){ if(IsIconic(ui.win)) ShowWindow(ui.win,SW_RESTORE); SetForegroundWindow(ui.win); }
