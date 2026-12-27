"""lines.py <pdf> <page>: what is drawn on a page of a maker's manual, how much of it, and where; the page as a picture in /tmp/planes/pg.png."""
import sys,pymupdf as fitz,collections
d=fitz.open(sys.argv[1]); p=d[int(sys.argv[2])-1]; L=p.get_drawings(); print(p.rect,len(L),'drawings',len(p.get_images()),'pictures')
p.get_pixmap(dpi=int(sys.argv[3]) if len(sys.argv)>3 else 130).save('/tmp/planes/pg.png')
