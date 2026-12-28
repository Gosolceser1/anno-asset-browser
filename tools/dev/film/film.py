"""film.py <full|look> <scene..>: records the showcase of the exploded view, frame by frame on a clock of its own.
full: 2560x1440, every 60th of a second, $S/film/<scene>/00001.jpg; look: a sheet of stills of each scene."""
import sys,os,time,math,shutil,traceback; S=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,S)
from concurrent.futures import ThreadPoolExecutor
from types import SimpleNamespace as N
from PIL import Image,ImageChops,ImageDraw,ImageFont,ImageFilter
import xvbase as X
FULL=sys.argv[1]=="full"; W,H=3840,2160; OW,OH=(3840,2160) if FULL else (2560,1440); K=W/OW; Z=OW/2560; z=lambda n:round(n*Z); FPS=60; real=time.perf_counter
class Clock:
    now=None
    def __call__(self): return real() if self.now is None else self.now
clock=time.perf_counter=Clock()
def font(size,bold=False): return ImageFont.truetype("C:/Windows/Fonts/"+("segoeuib.ttf" if bold else "segoeui.ttf"),size)
ease=lambda t:(lambda t:t*t*(3-2*t))(max(0.0,min(1.0,t)))
def words(title,line):
    """The caption as a picture with a soft shadow, for the top left."""
    a,b=font(z(66),True),font(z(34)); im=Image.new("RGBA",(z(1900),z(190))); d=ImageDraw.Draw(im)
    for c,blur in (((0,0,0,230),z(7)),(None,0)):
        d.rounded_rectangle((z(20),z(26),z(28),z(152)),z(4),fill=c or (232,150,62,255))
        d.text((z(50),z(10)),title,font=a,fill=c or (255,255,255,255)); d.text((z(52),z(104)),line,font=b,fill=c or (214,220,230,255))
        if blur: im=im.filter(ImageFilter.GaussianBlur(blur)); d=ImageDraw.Draw(im)
    return im
def middle(title,line,small=""):
    im=Image.new("RGBA",(OW,OH),(12,15,22,120)); d=ImageDraw.Draw(im)
    for text,f,y,c in ((title,font(z(150),True),z(520),(255,255,255,255)),(line,font(z(58)),z(720),(240,190,120,255)),(small,font(z(38)),z(815),(205,212,224,255))):
        w=d.textlength(text,font=f)
        d.text(((OW-w)/2+3,y+4),text,font=f,fill=(0,0,0,200)); d.text(((OW-w)/2,y),text,font=f,fill=c)
    return im
def pointer(size=46):
    k=size/20*4; p=[(0,0),(0,17),(4,13.4),(6.8,19.6),(9.6,18.4),(6.9,12.4),(12.2,12.4)]
    im=Image.new("RGBA",(int(14*k),int(21*k))); d=ImageDraw.Draw(im); q=[(x*k+k*.6,y*k+k*.6) for x,y in p]
    d.polygon(q,fill=(255,255,255,255)); d.line(q+[q[0],q[1]],fill=(15,15,15,255),width=int(k*1.1),joint="curve")
    return im.resize((im.width//4,im.height//4),Image.LANCZOS)
HAND=pointer(z(46))
def glow(im,strength=.55):
    """What is bright and warm shines into its surroundings, as through a lens."""
    small=im.resize((960,540),Image.BILINEAR); a,g,b=small.split()
    fire=ImageChops.subtract(a,b).point(lambda q:max(0,min(255,int((q-105)*2.6)))); hot=ImageChops.multiply(small,Image.merge("RGB",[fire]*3)); wide=hot.filter(ImageFilter.GaussianBlur(26)); near=hot.filter(ImageFilter.GaussianBlur(7))
    both=ImageChops.add(wide.point(lambda q:int(q*strength*1.5)),near.point(lambda q:int(q*strength*.6)))
    return ImageChops.screen(im,both.resize(im.size,Image.BICUBIC))
BAR=(OH-int(OW/2.39))//2
def shade():
    """A soft darkening towards the corners, 1 in the middle."""
    w,h=160,90; im=Image.new("L",(w,h)); im.putdata([int(255*(1-.34*max(0,min(1,(math.hypot((x-w/2+.5)/(w/2),(y-h/2+.5)/(h/2))-.55)/.86))**2)) for y in range(h) for x in range(w)])
    return Image.merge("RGB",[im.resize((OW,OH),Image.BICUBIC)]*3)
SHADE=shade(); SUB=int(os.environ.get("SUB","4")) if FULL else 1; SHUTTER=.5
GRAIN=[Image.merge("RGB",[Image.effect_noise((OW,OH),1.5)]*3) for _ in range(12)] if FULL else None
class Film:
    def __init__(s,app,b): s.app,s.b=app,b; s.pool=ThreadPoolExecutor(6); s.jobs=[]
    def open(s,name,wait=60):
        clock.now=None; s.v=v=X.show(s.app,s.b,name,wait); t=real()
        while getattr(s.b.mesh_viewer.model,"first_stage",False) is True and real()-t<wait: X.pump(s.app,.2)
        s.v=v=s.b.mesh_viewer; X.pump(s.app,1.5); s.size(); s.T=v.exploded; v.show_overlays.set(False)
        return v
    def size(s):
        """The app's own full screen (F11), in front, with names that can be read in a video."""
        from tkinter import ttk; import exploded_card
        for _ in range(3):
            if (s.v.canvas.winfo_width(),s.v.canvas.winfo_height())==(W,H): break
            if s.app.full_view: s.app.toggle_full_view(); X.pump(s.app,.6)
            s.app.toggle_full_view(); X.pump(s.app,1.2)
        s.app.attributes("-topmost",True); exploded_card.WRAP=820
        ttk.Style(s.v).configure(s.v._label_style,font=("Segoe UI",-42)); X.pump(s.app,.4)
        print("canvas",s.v.canvas.winfo_width(),s.v.canvas.winfo_height(),flush=True)
    def shot(s):
        import ctypes; g=s.v._gl.gl; g.make_current(); w,h=g.client_size(); d=(ctypes.c_ubyte*(w*h*4))()
        g.glReadBuffer(0x0404); g.glReadPixels(0,0,w,h,0x1908,0x1401,d); return d,w,h
    def card(s):
        """(picture, x, y) of the card, which is a window of its own over the canvas."""
        from PIL import ImageGrab
        f=s.T.card._frame
        if f is None or not f.winfo_viewable(): return None
        x,y,w,h=f.winfo_rootx(),f.winfo_rooty(),f.winfo_width(),f.winfo_height()
        return ImageGrab.grab((x,y,x+w,y+h)),x-s.v.canvas.winfo_rootx(),y-s.v.canvas.winfo_rooty()
    def ready(s):
        """The exploded view with its names and facts found, still closed."""
        v,T=s.v,s.T; v.show_exploded.set(True); T.shown(); t=real()
        while (v.explosion is None or not T._heard) and real()-t<40: X.pump(s.app,.05)
        X.pump(s.app,1.5); T.put_together(); X.pump(s.app,1.5); v.explosion.open_to(0.0)
    def scene(s,name,title="",line=""):
        s.name=name; s.n=0; s.cards=True; s.caption=words(title,line) if title else None; s.over=None; s.mouse=None; s.ring=None; s.stills=[]; s.quiet=False; s.hard=False; s.seen=None; s.look=None; s.rate=1.0; s.shake=0.0; s.took=0; s.bars=0.0
        s.dir=f"{S}/film/{name}"; FULL and (shutil.rmtree(s.dir,True),os.makedirs(s.dir))
        v=s.v; v._flash_hint(""); played=v._anim_time; clock.now=real(); v._anim_start=clock.now-played/v._speed(); s.t0=clock.now; s.log=[]
    def at(s): return s.n/FPS
    def frame(s,last=None):
        v=s.v; new=(v.yaw,v.pitch,v.zoom,*(s.look or ())); old=s.seen or new; subs=1 if s.quiet else SUB; start=clock.now; raws=[]
        for i in range(subs):
            # The shutter is open for the last part of the frame; the last moment is the frame's own.
            k=1-SHUTTER*(subs-1-i)/subs; clock.now=start+k*s.rate/FPS; v.yaw,v.pitch,v.zoom,*look=(a+(b-a)*k for a,b in zip(old,new)); look and setattr(v,"center",look); jx=s.shake*math.sin(s.n*2.9+k*2.9); jy=s.shake*math.sin(s.n*3.7+k*3.7+1); s.app.update(); v.pan[0]+=jx; v.pan[1]+=jy
            if v._anim_after is not None:
                try: v.after_cancel(v._anim_after)
                except Exception: pass
                v._anim_after=None
            if v.is_moving(): v._animation_tick()
            else: v.render()
            v.pan[0]-=jx; v.pan[1]-=jy
            if not s.quiet and FULL: raws.append(s.shot())
        s.seen=(v.yaw,v.pitch,v.zoom,*(s.look or ()))
        if s.quiet: s.t0=clock.now; return
        s.n+=1
        if not FULL and s.n%30!=1: return
        raws=raws or [s.shot()]; card=s.card() if v.show_exploded.get() and s.cards else None; a=s.at(); mouse,ring=s.mouse,s.ring; over,cap,bars,hard=s.over,s.caption,s.bars,s.hard; n=s.n; left=None if last is None else last-a
        def finish():
            im=None
            for i,(d,w,h) in enumerate(raws):
                one=Image.frombuffer("RGBA",(w,h),d,"raw","RGBA",0,-1).convert("RGB"); one=one if one.size==(OW,OH) else one.resize((OW,OH),Image.BICUBIC); im=one if im is None else Image.blend(im,one,1/(i+1))
            im=ImageChops.multiply(glow(im),SHADE)
            if FULL: im=ImageChops.add(im,GRAIN[n*7%12],1,-128)
            if card is not None: c=card[0]; im.paste(c.resize((round(c.width/K),round(c.height/K)),Image.LANCZOS),(round(card[1]/K),round(card[2]/K)))
            if cap is not None:
                k=ease((a-.15)/.4)*(1 if left is None else ease(left/.4)); dx=int(-z(40)*(1-ease((a-.15)/.5)))
                m=cap.getchannel("A").point(lambda q:int(q*k)); im.paste(cap,(z(44)+dx,z(36)),m)
            if over is not None:
                pic,k=over; im.paste(pic,(0,0),pic.getchannel("A").point(lambda q:int(q*k)))
            if ring is not None:
                x,y,k=ring; c=z(100); o=Image.new("RGBA",(2*c,2*c)); r=int(z(18)+z(62)*k)
                ImageDraw.Draw(o).ellipse((c-r,c-r,c+r,c+r),outline=(255,176,84,int(255*(1-k))),width=z(7)); im.paste(o,(int(x/K)-c,int(y/K)-c),o)
            if mouse is not None: im.paste(HAND,(int(mouse[0]/K),int(mouse[1]/K)),HAND)
            if bars>0: q=int(BAR*bars); im.paste((0,0,0),(0,0,OW,q)); im.paste((0,0,0),(0,OH-q,OW,OH))
            dim=1 if hard else min(ease(a/.25),1 if left is None else ease(left/.25))
            if dim<1: im=im.point(lambda q:int(q*dim))
            if FULL: im.save(f"{s.dir}/{n:05d}.jpg",quality=95,subsampling=0)
            else: s.stills.append(im.resize((640,360)))
        if FULL:
            s.jobs.append(s.pool.submit(finish))
            while len(s.jobs)>9: s.jobs.pop(0).result()
        else: finish()
    def run(s,seconds,each=None,last=None):
        """*each*(share 0..1, seconds since the scene began) before every frame."""
        n=round(seconds*FPS)
        for i in range(n):
            if each: each((i+1)/n)
            if s.ring:
                x,y,k=s.ring; s.ring=(x,y,k+1/24) if k<.95 else None
            s.frame(last)
    def end(s):
        for j in s.jobs: j.result()
        s.jobs=[]
        print("scene",s.name,"frames",s.n,"seconds",round(s.n/FPS,1),"gl",s.v._gl.gl.glGetError(),flush=True)
        if not FULL:
            c=5; r=-(-len(s.stills)//c); o=Image.new("RGB",(640*c,360*r))
            for i,p in enumerate(s.stills): o.paste(p,(640*(i%c),360*(i//c)))
            o.resize((o.width*5//8,o.height*5//8),Image.LANCZOS).save(f"{S}/film/look_{s.name}.png")
        clock.now=None; s.v._anim_start=real()-s.v._anim_time/s.v._speed()
    # what a user does
    def event(s,x,y,num=1,state=0): return N(x=int(x),y=int(y),num=num,state=state,time=int(clock()*1000),x_root=0,y_root=0)
    def go(s,x,y,seconds,also=None):
        a=s.mouse or (x+700,y+600)
        def each(k):
            e=ease(k); s.mouse=(a[0]+(x-a[0])*e,a[1]+(y-a[1])*e); s.T.hover.moved(s.event(*s.mouse)); also and also(k)
        s.run(seconds,each)
    def click(s,state=0,twice=False):
        x,y=s.mouse; s.ring=(x,y,0); e=s.event(x,y,state=state); s.v._press(e); s.v._release(e)
        if twice: s.v._press_again(e); s.v._release(e)
    def place(s,part,unit=None):
        """Where a click hits (part, unit): tried around the middle of its box."""
        from exploded_labels import on_screen
        import exploded_hand
        v,e=s.v,s.v.explosion; P,V,_=v._gl._camera(v); on=on_screen(P,V,W,H); x,y=on(e.box_of(part,unit).middle)[:2]
        for r in range(0,640,30):
            for q in range(10 if r else 1):
                a,b=x+r*math.cos(q*.628),y+r*math.sin(q*.628)
                if not (40<a<W-40 and 40<b<H-40): continue
                n=exploded_hand.number_at(v,int(a),int(b))
                if n is not None:
                    p,u=e.place_of(e.split.piece_with(n))
                    if p==part and unit in (None,u): return a,b
        print("  not found on screen",part,unit); return x,y
