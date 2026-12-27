"""Delta, 2007, on the A330-300 and -200: measured on N812NW, 2 June 2013, left side, and N855NW, 30 June 2013, left side. Letters and sign after the airline's logo."""
from a330 import *; from delta717 import word,NAVY,RED,DARK; from british787 import affine
KIND={'like-DL-A333':A333,'like-DL-A332':A332P}
def fin(s):
    """From the enlarged photo of N812NW to the fin of each type."""
    m=s.marks; f=affine([(700,430),(1009,117),(1177,104),(1003,540)],[m[k] for k in('finl','finlt','fintt','fintf')]); p=lambda t,c:'<path d="M'+'L'.join('%.1f,%.1f'%f(*q) for q in pts(t))+f'z" fill="{c}"/>'
    return p('895,211 1180,211 1160,229 951,349 845,283 820,260',RED)+p('770,337 820,260 845,283 951,349 929,560 888,560 792,337',DARK)+p('1130,287 995,380 1048,417 1080,440 1150,300',RED)+p('995,380 1048,417 1080,440 1010,560 962,560',DARK)
def draw(name,plain=True):
    s=KIND[name]; g=(lambda x:x) if s is A333 else (lambda x:x-126 if x<1500 else x-212 if x>1700 else x-126-(x-1500)*.43)
    line=pts('246,215 262,211.500 300,208.500 340,206 502,200.500 677,192')+[(g(x),y) for x,y in pts('791,186.500 1000,182 1250,179.500 1410,179 1548,180.500 1660,183 1783,188.500 1858,193 1945,199')]
    if s is A332P: line=[q for i,q in enumerate(line) if i!=5]
    belly=smooth(line)+'V260H246z'; x=g(1872); flag=f'<g transform="translate({x:.0f},45)"><path d="M0,0h33v12.500h-33z" fill="#f3f4f5"/>'+''.join(f'<path d="M0,{i*1.923:.2f}h33v.960h-33z" fill="#c8404a"/>' for i in range(7))+'<path d="M0,0h13.500v6.700h-13.500z" fill="#33477f"/></g>'
    return plane(s,hull=f'<path d="{belly}" fill="url(#bl)"/>',tail=fin(s),top=(word(306.800,348.500,372.700,554.400,38,63.500,40.500,62.500) if s is A333 else word(291,332.500,356.500,536,38,63.500,40.500,62.500))+flag,fin_colour=NAVY,parts={'cowl':'url(#nc)','tip':'#18235c'},belly_line='#5b6590',
      defs=grad('bl',178,226,(0,'#1f2f78'),(.6,'#18235c'),(1,'#0d1439'))+grad('nc',159,284,(0,'#22357f'),(.22,'#3350ab'),(.55,'#1f2f78'),(1,'#0b1133')))
if __name__=='__main__': run(draw,KIND)
