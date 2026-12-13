"""Writes six generated test songs (no copyrighted audio) into a folder.

Usage: python make-test-songs.py <folder>   (needs numpy)
"""
import numpy as np, wave, sys, os
r=44100
out=sys.argv[1]
rng=np.random.default_rng(1)
def save(name, x):
    x=np.clip(x,-1,1); s=(np.stack([x,x],1)*32767).astype('<i2')
    with wave.open(os.path.join(out,name+'.wav'),'wb') as w:
        w.setnchannels(2); w.setsampwidth(2); w.setframerate(r); w.writeframes(s.tobytes())
def beat(bpm, sec, kick=0.8, hat=0.2, pad_hz=220, pad=0.1, bright=False):
    n=int(sec*r); x=np.zeros(n); t=np.arange(n)/r
    x+=pad*np.sin(2*np.pi*pad_hz*t)*(1+0.3*np.sin(2*np.pi*0.2*t))
    every=int(60/bpm*r)
    k=np.arange(int(0.15*r))/r
    kk=kick*np.sin(2*np.pi*(60+80*np.exp(-k*30))*k)*np.exp(-k*20)
    for s in range(0,n-len(kk),every): x[s:s+len(kk)]+=kk
    if hat:
        h=rng.uniform(-1,1,int(0.03*r))*hat*np.exp(-np.arange(int(0.03*r))/r*120)
        for s in range(every//2,n-len(h),every): x[s:s+len(h)]+=h
    if bright: x+=0.08*rng.uniform(-1,1,n)
    return x
save('01 夜の歩道 (90 BPM, tenang)', beat(90,60,kick=0.3,hat=0.05,pad=0.08))
save('02 Pagi Cerah (128 BPM)', beat(128,60,kick=0.9,hat=0.4,bright=True,pad_hz=880))
save('03 Hujan Pelan', 0.05*np.sin(2*np.pi*110*np.arange(60*r)/r)*(1+0.5*np.sin(2*np.pi*0.1*np.arange(60*r)/r)))
save('04 Lari Malam (140 BPM)', beat(140,60,kick=0.9,hat=0.1,pad_hz=110,pad=0.2))
save('05 Dinamis', np.concatenate([beat(100,30,kick=0.05,hat=0.0,pad=0.02), beat(100,30,kick=0.9,hat=0.3,pad=0.3)]))
save('06 Sunyi', np.zeros(20*r))
