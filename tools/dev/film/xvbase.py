"""xvbase.py <game> <tag> <name...>: still pictures of the named buildings, for comparing before/after."""
import os,sys,time
R='C:/Users/vadim/Desktop/anno-rda-extract/'; S=os.path.dirname(os.path.abspath(__file__))
def open_app(game):
    import ctypes; ctypes.windll.shcore.SetProcessDpiAwareness(1)     # as the app does
    sys.setswitchinterval(0.0005)     # as anno_rda_gui.main does
    os.environ["ANNO_RDA_LOG_DIR"]=os.path.join(S,"log"+game); os.makedirs(os.environ["ANNO_RDA_LOG_DIR"],exist_ok=True)
    sys.path.insert(0,R+'app')
    import anno_rda_gui, anno_rda_extract as core
    app=anno_rda_gui.App(); app.game=game
    inst=core.Install.detect(game,None); app.install_path=inst.root
    refs=core.load_order(inst,"index",lambda m:None); readers={}
    def load(ref):
        r=readers.setdefault(ref.name,core.Reader(path=ref.path,name=ref.name)); return core.parse_rda(r,ref.name)
    winner,_,_=core.merged_view(refs,load)
    app.geometry("1100x800"); app.update()
    sys.path.append(S); import tile; tile.place(app)
    b=app.browser; b._scan_done(readers,winner,refs); app.update()
    t=time.time()
    pump(app,6)
    return app,b
def pump(app,s):
    app.after(max(1,int(s*1000)),app.quit); app.mainloop()
def show(app,b,name,wait=60):
    c=min((p for p in b.entries if p.endswith("/"+name+".cfg")),key=len)
    a,e=b.entries[c]; b.preview_token+=1; tok=b.preview_token; b.current_cfg_path=c
    t0=time.time(); b.mesh_viewer=None; b._load_cfg(tok,c,a,e)
    while time.time()-t0<wait and b.mesh_viewer is None: pump(app,.02)
    v=b.mesh_viewer; pump(app,2)
    print("==",c,"viewer",bool(v),"s",round(time.time()-t0,1),"tris",len(v.model.triangles),flush=True)
    return v
if __name__=="__main__":
    game,tag,names=sys.argv[1],sys.argv[2],sys.argv[3:]
    app,b=open_app(game)
    for n in names:
        try:
            import random; random.seed(1)
            v=show(app,b,n); v.play.set(False); pump(app,.5)
            for t in (0.0,1.5):
                v._anim_time=t
                if v.animation is not None: v._apply_pose()
                v.render(); v.render(); v._gl.capture().convert("RGB").save(f"{S}/xv/{tag}_{game}_{n}_{t}.png")
        except Exception:
            import traceback; traceback.print_exc()
    os._exit(0)
