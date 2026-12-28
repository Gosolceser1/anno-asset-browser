"""Puts a test window into the quarter of the screen that the other app windows cover least.
First thing in the script: ctypes.windll.shcore.SetProcessDpiAwareness(1), as the app does; else it is 35 px too tall."""
import ctypes
from ctypes import wintypes as w
U=ctypes.windll.user32
def _rect(h):
    r=w.RECT(); U.GetWindowRect(w.HWND(h),ctypes.byref(r)); return r.left,r.top,r.right,r.bottom
def others(own):
    found=[]
    @ctypes.WINFUNCTYPE(ctypes.c_bool,w.HWND,w.LPARAM)
    def see(h,_):
        t=ctypes.create_unicode_buffer(200); U.GetWindowTextW(h,t,200)
        if h!=own and U.IsWindowVisible(h) and not U.IsIconic(h) and "Anno Asset Browser" in t.value: found.append(_rect(h))
        return True
    U.EnumWindows(see,0); return found
def place(app):
    app.update(); own=int(app.wm_frame(),16); a=w.RECT(); U.SystemParametersInfoW(0x30,0,ctypes.byref(a),0)
    W,H=(a.right-a.left)//2,(a.bottom-a.top)//2; seen=others(own)
    tiles=[(a.left+W*i,a.top+H*j,a.left+W*i+W,a.top+H*j+H) for j in (1,0) for i in (1,0)]
    cover=lambda t:sum(max(0,min(t[2],r[2])-max(t[0],r[0]))*max(0,min(t[3],r[3])-max(t[1],r[1])) for r in seen)
    t=min(tiles,key=cover)
    app.attributes("-fullscreen",True)      # the user: tests in full screen on the main screen
    app.update(); print("tile",t,"other windows",len(seen),"covered",cover(t),"now",_rect(own),flush=True)
