import numpy as np,sys
from PIL import Image,ImageDraw
b='out/'
g=Image.open(b+'gpui.png').convert('RGB'); c=Image.open(b+'chrome.png').convert('RGB'); print(g.size,c.size)
G=np.asarray(g).astype(int);C=np.asarray(c).astype(int); D=np.abs(G-C).max(2)
n=['card+shadow','text 14px','letter-spacing','scale .97','rotate 6deg','blur 4px','backdrop+saturate','3D tilt','gradient mask','group opacity']
for i,k in enumerate(n):
    y,x=(i//5)*240,(i%5)*400; d=D[y:y+240,x:x+400]
    print(f'{k:18} mean {d.mean():6.3f}  max {d.max():3}  >8/255: {100*(d>8).mean():5.2f}%  >32/255: {100*(d>32).mean():5.2f}%')
o=Image.new('RGB',(2000,1440+20),'white');o.paste(c,(0,0));o.paste(g,(0,490));o.paste(Image.fromarray((255-np.clip(D*4,0,255)).astype('uint8')),(0,980));o.save(b+'cmp.png')
