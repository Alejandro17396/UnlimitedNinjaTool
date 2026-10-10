from pathlib import Path
from html import escape
import json
from PIL import Image
from reportlab.pdfgen import canvas
from reportlab.lib import colors
from reportlab.lib.pagesizes import A4
from reportlab.lib.styles import ParagraphStyle
from reportlab.platypus import Paragraph
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.lib.utils import ImageReader
from content import PAGES

ROOT = Path(__file__).resolve().parent
OUT = ROOT.parents[2] / 'output' / 'pdf'
TMP = ROOT.parents[2] / 'tmp' / 'pdfs' / 'full-guide'
OUT.mkdir(parents=True, exist_ok=True)
for name, file in [('Guide','arial.ttf'), ('GuideBold','arialbd.ttf'), ('GuideItalic','ariali.ttf')]:
    pdfmetrics.registerFont(TTFont(name, str(Path('C:/Windows/Fonts') / file)))
W,H=A4
M=34
CW=W-2*M
NAVY=colors.HexColor('#182A36')
INK=colors.HexColor('#283C49')
MUTED=colors.HexColor('#566C7A')
ORANGE=colors.HexColor('#CF653C')
PALE=colors.HexColor('#F1F5F7')
LINE=colors.HexColor('#D8E1E6')
TOTAL=len(PAGES)+2
METRICS=[]

def ptext(c, text, x, top, width, size=10.5, leading=None, bold=False, color=INK):
    style=ParagraphStyle('p',fontName='GuideBold' if bold else 'Guide',fontSize=size,
                         leading=leading or size*1.28,textColor=color,spaceAfter=0)
    p=Paragraph(escape(text),style)
    _,height=p.wrap(width,2000)
    if c is not None: p.drawOn(c,x,top-height)
    return height

def footer(c,n,li):
    c.setStrokeColor(LINE); c.setLineWidth(.6); c.line(M,42,W-M,42)
    c.setFont('Guide',8);c.setFillColor(MUTED)
    c.drawString(M,27,'UNLIMITED NINJA  /  '+('GUÍA DE USO' if li==0 else 'USER GUIDE'))
    c.drawCentredString(W/2,27,'10.10.2026')
    label='Índice' if li==0 else 'Contents'
    c.drawRightString(W-M-45,27,label)
    c.linkRect('', 'contents',(W-M-105,21,W-M-42,38),relative=0,thickness=0)
    c.setFont('GuideBold',8);c.drawRightString(W-M,27,f'{n:02d} / {TOTAL:02d}')

def header(c,small,title,intro,n,li):
    c.setFillColor(ORANGE);c.rect(M,H-47,25,3,fill=1,stroke=0)
    c.setFont('GuideBold',8);c.setFillColor(MUTED)
    c.drawString(M+35,H-48,small.upper())
    if n>2: c.drawRightString(W-M,H-48,f'{n-2:02d}')
    th=ptext(c,title,M,H-69,CW,22,26,bold=True,color=NAVY)
    ih=ptext(c,intro,M,H-79-th,CW,10.3,13.2,color=MUTED)
    return H-94-th-ih

def picture(c,path,x,top,width,maxheight,crop=None):
    im=Image.open(path).convert('RGB')
    if crop:im=im.crop(crop)
    scale=min(width/im.width,maxheight/im.height)
    iw,ih=im.width*scale,im.height*scale
    xx=x+(width-iw)/2
    c.setFillColor(PALE);c.setStrokeColor(LINE)
    c.roundRect(xx-3,top-ih-3,iw+6,ih+6,4,fill=1,stroke=1)
    c.drawImage(ImageReader(im),xx,top-ih,iw,ih,mask='auto')
    return top-ih

def blocks_height(blocks,tip,li,size,width):
    height=0
    for head,body in blocks:
        height+=ptext(None,head[li],0,0,width,size+.2,size*1.24,bold=True)+4
        height+=ptext(None,body[li],0,0,width,size,size*1.27)+10
    return height+ptext(None,tip[li],0,0,width-20,size-.5,(size-.5)*1.27)+19

def draw_blocks(c,page,li,top):
    size=10.5
    while blocks_height(page['blocks'],page['tip'],li,size,CW)>top-57 and size>9.4:
        size-=.1
    need=blocks_height(page['blocks'],page['tip'],li,size,CW)
    if need>top-57:raise RuntimeError(f'Overflow {page["key"]} {li}: {need} > {top-57}')
    METRICS.append(dict(page=page['key'],lang=li,size=round(size,1),body_top=round(top,1),height=round(need,1)))
    for head,body in page['blocks']:
        hh=ptext(c,head[li],M,top,CW,size+.2,size*1.24,bold=True,color=NAVY)
        top-=hh+4
        top-=ptext(c,body[li],M,top,CW,size,size*1.27)+10
    h=ptext(None,page['tip'][li],0,0,CW-20,size-.5,(size-.5)*1.27)+19
    c.setFillColor(PALE);c.roundRect(M,top-h,CW,h,4,fill=1,stroke=0)
    c.setFillColor(ORANGE);c.rect(M,top-h,3,h,fill=1,stroke=0)
    ptext(c,page['tip'][li],M+12,top-9,CW-24,size-.5,(size-.5)*1.27,color=INK)

def editorial(c,page,li,top):
    # Four reference cards, read left to right and then down.
    gap=18;col=(CW-gap)/2;card_h=220; ytop=top-17
    for i,(head,body) in enumerate(page['blocks']):
        x=M+(i%2)*(col+gap);y=ytop-(i//2)*(card_h+18)
        c.setFillColor(PALE);c.roundRect(x,y-card_h,col,card_h,6,fill=1,stroke=0)
        c.setFillColor(ORANGE);c.rect(x+14,y-22,20,3,fill=1,stroke=0)
        hh=ptext(c,head[li],x+14,y-39,col-28,12,15,bold=True,color=NAVY)
        bh=ptext(c,body[li],x+14,y-49-hh,col-28,11,15.2)
        if hh+bh+49>card_h-10:raise RuntimeError('Reference card overflow '+page['key'])
    tiptop=ytop-2*card_h-30
    ptext(c,page['tip'][li],M,tiptop,CW,10,13,color=MUTED)

def cover(c,li):
    lang='es' if li==0 else 'en'
    c.setFillColor(NAVY);c.rect(0,H-310,W,310,fill=1,stroke=0)
    c.setFillColor(ORANGE);c.roundRect(M,H-87,48,48,7,fill=1,stroke=0)
    c.setFont('GuideBold',19);c.setFillColor(colors.white);c.drawCentredString(M+24,H-70,'UN')
    c.setFont('GuideBold',10);c.drawString(M+63,H-61,'UNLIMITED NINJA')
    c.setFont('Guide',9);c.setFillColor(colors.HexColor('#B8CBD6'))
    c.drawString(M+63,H-77,'DESKTOP  /  '+('ESPAÑOL' if li==0 else 'ENGLISH'))
    title='Guía de uso' if li==0 else 'User guide'
    ptext(c,title,M,H-122,CW,34,39,bold=True,color=colors.white)
    ptext(c,'Del catálogo a tu configuración' if li==0 else 'From catalogue to build',M,H-175,CW,17,22,color=colors.HexColor('#E7EEF2'))
    ptext(c,'Un recorrido práctico por todas las pantallas de la aplicación.' if li==0 else 'A practical tour of every section in the application.',M,H-218,CW,11,15,color=colors.HexColor('#B8CBD6'))
    bottom=picture(c,ROOT/'screens'/f'home-{lang}.png',M,H-274,CW,355)
    ptext(c,'CONSULTAR  /  CONSTRUIR  /  EXPLORAR  /  MANTENER' if li==0 else 'BROWSE  /  BUILD  /  EXPLORE  /  MAINTAIN',M,bottom-23,CW,9,12,bold=True,color=ORANGE)
    ptext(c,'Capturas reales en español. Índice navegable, instrucciones breves y un ejercicio para empezar.' if li==0 else 'Real English-interface screenshots. Clickable contents, concise instructions and a first-build exercise.',M,bottom-49,CW,11,15)
    ptext(c,'Edición: 10 de octubre de 2026 · Aplicación 0.1.0' if li==0 else 'Edition: 10 October 2026 · Application 0.1.0',M,75,CW,9,12,color=MUTED)
    footer(c,1,li);c.showPage()

def contents(c,li):
    c.bookmarkPage('contents');c.addOutlineEntry('Índice' if li==0 else 'Contents','contents',0)
    top=header(c,'UNLIMITED NINJA','Índice' if li==0 else 'Contents',
               'Pulsa un título para ir al apartado. El enlace del pie vuelve a esta página.' if li==0 else 'Select a title to open its section. The footer link returns to this page.',2,li)
    y=top-16
    for i,page in enumerate(PAGES):
        # One column keeps long section names clear and leaves room for group labels.
        if i==0 or page['group']!=PAGES[i-1]['group']:
            y-=6
            c.setFont('GuideBold',8);c.setFillColor(ORANGE);c.drawString(M,y,page['group'][li].upper());y-=14
        c.setFont('Guide',10.2);c.setFillColor(INK)
        c.drawString(M+7,y,page['title'][li])
        c.setFont('GuideBold',10.2);c.drawRightString(W-M,y,str(i+3))
        c.linkRect('',page['key'],(M,y-4,W-M,y+13),relative=0,thickness=0)
        y-=16
    if y<51:raise RuntimeError(f'Contents overflow {y}')
    footer(c,2,li);c.showPage()

def build(li):
    lang='es' if li==0 else 'en'
    file=OUT/('Unlimited-Ninja-Guia-ES.pdf' if li==0 else 'Unlimited-Ninja-User-Guide-EN.pdf')
    c=canvas.Canvas(str(file),pagesize=A4,pageCompression=1)
    c.setTitle('Unlimited Ninja - '+('Guía de uso en español' if li==0 else 'English user guide'))
    c.setAuthor('Unlimited Ninja · Guía de uso')
    c.setSubject('Library, Builders, Generators and catalogue management')
    c.setViewerPreference('DisplayDocTitle','true')
    c.setPageCompression(1)
    cover(c,li);contents(c,li)
    for i,page in enumerate(PAGES):
        c.bookmarkPage(page['key']);c.addOutlineEntry(page['title'][li],page['key'],0)
        top=header(c,page['group'][li],page['title'][li],page['intro'][li],i+3,li)
        if page['shot']:
            crop=page.get('crop') or (214,91,1265,868)
            bottom=picture(c,ROOT/'screens'/f'{page["shot"]}-{lang}.png',M,top-5,CW,350,crop)
            caption=('Vista de la aplicación · interfaz en español' if li==0 else 'Application view · English interface')
            ptext(c,caption,M,bottom-9,CW,7.6,10,color=MUTED)
            draw_blocks(c,page,li,bottom-31)
        else:editorial(c,page,li,top)
        footer(c,i+3,li);c.showPage()
    c.save()
    print(json.dumps({'file':str(file),'pages':TOTAL,'bytes':file.stat().st_size},ensure_ascii=False))

if __name__=='__main__':
    build(0);build(1)
    TMP.mkdir(parents=True, exist_ok=True)
    (TMP/'layout-metrics.json').write_text(json.dumps(METRICS,indent=2),encoding='utf-8')
