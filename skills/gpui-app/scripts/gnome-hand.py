# A mouse, keyboard and camera for a GNOME desktop without a screen, to try an app there by hand. Start it inside that desktop:
#   systemd-run --user --unit=hand python3 gnome-hand.py
# Then write lines to the socket $XDG_RUNTIME_DIR/hand; each is answered with "ok" or what went wrong:
#   move x y, click [x y], rclick [x y], down, up, key ctrl+a, type words, wait seconds, shot file.ppm
import gi, sys, os, socket, threading, time
gi.require_version('Gst','1.0'); gi.require_version('Gio','2.0')
from gi.repository import Gio, GLib, Gst
Gst.init(None)
bus = Gio.bus_get_sync(Gio.BusType.SESSION)
def call(name, path, iface, m, args=None):
    return bus.call_sync(name, path, iface, m, args, None, 0, 10000, None)
RD='org.gnome.Mutter.RemoteDesktop'; SC='org.gnome.Mutter.ScreenCast'
rd = call(RD,'/org/gnome/Mutter/RemoteDesktop',RD,'CreateSession')[0]
sid = call(RD,rd,'org.freedesktop.DBus.Properties','Get',GLib.Variant('(ss)',(RD+'.Session','SessionId')))[0]
sc = call(SC,'/org/gnome/Mutter/ScreenCast',SC,'CreateSession',GLib.Variant('(a{sv})',({'remote-desktop-session-id':GLib.Variant('s',sid)},)))[0]
st = call(SC,sc,SC+'.Session','RecordMonitor',GLib.Variant('(sa{sv})',('',{'cursor-mode':GLib.Variant('u',1)})))[0]
last=[None]
def added(c,s,p,i,n,args):
    node=args[0]
    pipe=Gst.parse_launch(f'pipewiresrc path={node} keepalive-time=200 ! videoconvert ! video/x-raw,format=RGB ! appsink name=s max-buffers=1 drop=true sync=false')
    sink=pipe.get_by_name('s')
    pipe.set_state(Gst.State.PLAYING)
    def pull():
        while True:
            x=sink.emit('pull-sample')
            if x is None: time.sleep(.1); continue
            last[0]=x
    threading.Thread(target=pull,daemon=True).start()
bus.signal_subscribe(None,SC+'.Stream','PipeWireStreamAdded',st,None,0,added)
call(RD,rd,RD+'.Session','Start')
def do(m,sig,*a): call(RD,rd,RD+'.Session',m,GLib.Variant(sig,a))
def shot(f):
    time.sleep(.35)
    x=last[0]; c=x.get_caps().get_structure(0); w,h=c.get_value('width'),c.get_value('height')
    b=x.get_buffer(); ok,m=b.map(Gst.MapFlags.READ); stride=(w*3+3)&~3
    with open(f,'wb') as o:
        o.write(b'P6 %d %d 255\n'%(w,h))
        for y in range(h): o.write(bytes(m.data[y*stride:y*stride+w*3]))
    b.unmap(m)
def button(b,on): do('NotifyPointerButton','(ib)',b,on)
def key(k,on): do('NotifyKeyboardKeysym','(ub)',k,on)
K={'ctrl':0xffe3,'shift':0xffe1,'alt':0xffe9,'super':0xffeb,'enter':0xff0d,'esc':0xff1b,'tab':0xff09,'left':0xff51,'up':0xff52,'right':0xff53,'down':0xff54,'print':0xff61,'delete':0xffff,'space':0x20}
def run(line):
    w=line.split(); c=w[0]
    if c=='move': do('NotifyPointerMotionAbsolute','(sdd)',st,float(w[1]),float(w[2]))
    elif c in('click','rclick'):
        if len(w)>1: run(f'move {w[1]} {w[2]}'); time.sleep(.12)
        b=272 if c=='click' else 273
        button(b,True); time.sleep(.06); button(b,False)
    elif c=='down': button(272,True)
    elif c=='up': button(272,False)
    elif c=='key':
        ks=[K.get(k) or ord(k) for k in w[1].split('+')]
        for k in ks: key(k,True); time.sleep(.03)
        for k in reversed(ks): key(k,False)
    elif c=='type':
        for ch in line[5:]: key(ord(ch),True); key(ord(ch),False); time.sleep(.03)
    elif c=='wait': time.sleep(float(w[1]))
    elif c=='shot': shot(w[1])
p=os.environ['XDG_RUNTIME_DIR']+'/hand'
try: os.unlink(p)
except OSError: pass
s=socket.socket(socket.AF_UNIX); s.bind(p); s.listen(5)
def serve():
    while True:
        c,_=s.accept()
        with c, c.makefile('rw') as f:
            for line in f:
                line=line.strip()
                if not line: continue
                try: run(line); f.write('ok\n')
                except Exception as e: f.write(f'{line}: {e}\n')
                f.flush()
threading.Thread(target=serve,daemon=True).start()
print('ready',flush=True)
GLib.MainLoop().run()
