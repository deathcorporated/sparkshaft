#!/usr/bin/env python3
"""Original procedural Foley for SPARKSHAFT. Produces 7-second 48 kHz stereo WAV."""
import array, math, random, sys, wave
from pathlib import Path
R=48000;D=7.;N=int(R*D);pi=math.pi;sin=math.sin;exp=math.exp
rng=random.Random(921493)
a=[array.array('f',[0])*N,array.array('f',[0])*N]
def event(at,length,proc,pan=0,gain=1):
 start=round(R*at); stop=min(N,start+round(R*length))
 gl=gain*math.sqrt((1-pan)/2);gr=gain*math.sqrt((1+pan)/2)
 for i in range(max(start,0),stop):
  q=proc((i-start)/R)
  a[0][i]+=q*gl;a[1][i]+=q*gr
def osc(hz,t):return sin(2*pi*hz*t)
def rand():return rng.uniform(-1,1)
def fog():
 val=0.
 def f(t):
  nonlocal val
  val=.992*val+.008*rand()
  env= min(1,t/.42,max(0,(D-t)/.52))
  return env*(.09*val+.014*osc(43.65,t)+.008*osc(65.41,t)*(.6+.4*osc(.22,t))+.003*osc(130.81,t))
 return f
event(0,7,fog())
def step(t):
 return exp(-t*40)*(.14*osc(75,t)+.13*rand()+.04*osc(293,t)) + .045*exp(-t*23)*osc(814,t)
for i,t in enumerate((.32,.56,.81,1.07,1.33,1.64)):
 event(t,.21,step, -.65+i*.085,.62+[.03,.18,.01,.19,.09,.26][i])
def mine_tick(t):
 return (1-exp(-t*300))*(.022*osc(1211,t)+.02*osc(604,t)+.014*osc(1965,t))*exp(-t*8)
for i,t in enumerate((.18,.92,1.89,2.24,2.91)):
 event(t,.58,mine_tick, .50 if i%2 else -.54,.43)
def wind(t):
 s=t/.46
 return (sin(pi*s)**2)*(.083*rand()+.035*osc(180+470*s,t)+.023*osc(40+32*s,t))
event(3.21,.46,wind,-.37,1.0)
hit=88/24
def pick(t):
 return (1-exp(-t*2000))*(.40*osc(82,t)*exp(-t*20)+.19*osc(137,t)*exp(-t*23)+.15*osc(1128,t)*exp(-t*31)+.115*osc(1738,t)*exp(-t*23)+.11*rand()*exp(-t*26))
event(hit,.58,pick,.15,1.0)
def crash(t):
 return (1-exp(-t*2500))*(.3*rand()*exp(-t*15)+.09*osc(50,t)*exp(-t*8))
event(hit+.005,.50,crash,.32,1.)
for j in range(33):
 dt=rng.random()**1.45*.77
 f=1000+rng.random()*4500
 dec=15+rng.random()*35
 amp=.045*(1-dt/.9)
 def shard(t,f=f,dec=dec,amp=amp):
  return (1-exp(-t*1500))*amp*exp(-t*dec)*(osc(f,t)+.21*osc(1.71*f,t)+.34*rand())
 event(hit+.014+dt,.32,shard,rng.uniform(-.88,.96),1.)
def bell(f):
 def ring(t):
  return (1-exp(-t*100))*exp(-t*2.50)*(.85*osc(f,t)+.22*osc(f*2.01,t)*exp(-t*4)+.11*osc(f*3.18,t)*exp(-t*7))
 return ring
for j,(t,n,g) in enumerate(((5.11,130.81,.14),(5.27,196,.16),(5.44,261.63,.19),(5.64,329.63,.16),(5.70,523.25,.049),(5.78,392,.12))):
 event(t,1.88,bell(n),[-.34,.26,.02,.4,-.23,-.04][j],g)
def logo_ping(t):
 return (1-exp(-t*950))*(.086*rand()*exp(-t*24)+.13*osc(516,t)*exp(-t*9)+.056*osc(1042,t)*exp(-t*10)+.026*osc(1678,t)*exp(-t*11))
event(5.31,.65,logo_ping,.3,.60)
# Small echo taps and short output fade for click-free playback.
dry=[array.array('f',x) for x in a]
for ch in range(2):
 for delay,g,other in ((.026,.082,1-ch),(.069,.051,ch),(.123,.038,1-ch)):
  d=round(delay*R)
  for i in range(d,N):a[ch][i]+=dry[other][i-d]*g
peak=max(max(abs(v) for v in x) for x in a);mult=min(1.,.92/peak)
pcm=array.array('h')
for i in range(N):
 fade=min(1.,(N-i)/(R*.18))
 for ch in range(2):pcm.append(round(32767*fade*mult*a[ch][i]))
if sys.byteorder!='little':pcm.byteswap()
out=Path(sys.argv[1]) if len(sys.argv)>1 else Path(__file__).with_name('sparkshaft-intro.wav')
with wave.open(str(out),'wb') as w:
 w.setnchannels(2);w.setsampwidth(2);w.setframerate(R);w.writeframes(pcm.tobytes())
print(f'{out}: {D:.2f} s stereo 48 kHz, peak {-20*math.log10(1/(peak*mult)):.1f} dBFS')

