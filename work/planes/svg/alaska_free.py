"""Alaska Airlines with the old signature, on the 737-400: measured on N778AS, 22 December 2014, both sides, and 1 July 2014. Signature and face in alaska_trace.py."""
from classic import *; import json
NAVY,TEAL='#1f3350','#4fae9e'; J=json.load(open(H.parent/'refs/logos/alaska_old.json')); PLANES={'N778AS':1}
q=lambda t:[(1230+x/4.414,-225+y/4.414) for x,y in pts(t)]
EDGE=q('700,318 640,293 560,263 520,249 420,238 370,243 310,257 240,268 205,298 160,348 75,453 63,528 44,560 29,620 18,698 20,758 45,838 82,898 105,948 150,1003 175,1040')
def draw(reg,plain=False):
    s=B734; e=smooth(EDGE)
    tail=f'<path d="{e}L1290,40H1440V-150z" fill="url(#fn)"/><path d="{e}" fill="none" stroke="{TEAL}" stroke-width="3"/><path d="{J["face"]}" fill="#eef0f0" fill-rule="evenodd"/>'
    hull=(f'<path d="M-10,105.500H181L176,108.500H-10z" fill="{TEAL}"/><path d="M-10,111H172L161,122.500H-10z" fill="{NAVY}"/>'
      f'<path d="M488,104.500H1130C1180,104.500 1220,105.500 1262,107L1262,108.800C1220,108 1180,107.500 1130,107.500H484z" fill="{TEAL}"/><path d="M480,110H1130C1170,110 1200,109.500 1250,109L1200,125H476z" fill="{NAVY}"/>')
    top=f'<path d="{J["word"]}" fill="{NAVY}" fill-rule="evenodd"/><path d="M205,25h20v13h-20z" fill="#8fb6d6"/><path d="M208,30.500h14" stroke="#d9d3a8" stroke-width="2"/>'
    if not plain:
        top+=letters(reg,957,77,12,' id="tail"',colour='#2b3440',wide=1.02,w=14)+'<g transform="translate(1081,20)"><path d="M0,0h24v11h-24z" fill="#f3f4f5"/>'+''.join(f'<path d="M0,{i*1.692:.2f}h24v.846h-24z" fill="#c8404a"/>' for i in range(7))+'<path d="M0,0h10v5.900h-10z" fill="#33477f"/></g>'
    cowl=f'<path d="M497,90h4.500q-4,45 -2.500,100h-4.500q-1.500,-55 2.500,-100z" fill="{TEAL}"/><path d="M505,90h14q-4,45 -2.500,100h-14q-1.500,-55 2.500,-100z" fill="{NAVY}"/>'
    return plane(s,hull=hull,tail=tail,top=top,cowl=cowl,defs=grad('fn',-215,10,(0,'#22374f'),(1,'#1b2d49')),parts={'cone':'#8d9499'},white_doors='')
if __name__=='__main__': run(draw,PLANES)
