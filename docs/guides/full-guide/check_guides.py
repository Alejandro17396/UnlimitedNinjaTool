from pathlib import Path
from PIL import Image,ImageDraw
from pypdf import PdfReader
import argparse,json
from content import PAGES
ROOT=Path(__file__).resolve().parent
OUT=ROOT.parents[2]/'output'/'pdf'
TMP=ROOT.parents[2]/'tmp'/'pdfs'/'full-guide'
parser=argparse.ArgumentParser(description='Check the bilingual guides and prepare visual review sheets.')
parser.add_argument('--text-only',action='store_true',help='Check PDF structure and screenshot files without requiring rendered pages.')
args=parser.parse_args()
for lang,name in [('es','Unlimited-Ninja-Guia-ES.pdf'),('en','Unlimited-Ninja-User-Guide-EN.pdf')]:
    reader=PdfReader(OUT/name)
    assert len(reader.pages)==len(PAGES)+2
    assert len(reader.outline)==len(PAGES)+1
    assert len(reader.pages[1].get('/Annots',[]))==len(PAGES)+1
    for i,page in enumerate(reader.pages):
        text=page.extract_text()
        assert len(text)>120,(lang,i)
        assert '\ufffd' not in text,(lang,i,'replacement glyph')
        if i>=2:
            title=PAGES[i-2]['title'][0 if lang=='es' else 1]
            assert title in text.replace('\n',' '),(lang,i,title)
    shots=[p for p in PAGES if p['shot']]
    for p in shots:
        with Image.open(ROOT/'screens'/f'{p["shot"]}-{lang}.png') as im:
            assert im.size==(1282,882),(p['shot'],lang,im.size)
    images=[] if args.text_only else sorted((TMP/f'render-{lang}').glob('page-*.png'))
    if not args.text_only:
        assert len(images)==len(reader.pages),'Render all pages with Poppler before running this check.'
    for start in range(0,len(images),6):
        board=Image.new('RGB',(1140,1120),'#dce3e7')
        draw=ImageDraw.Draw(board)
        for j,path in enumerate(images[start:start+6]):
            im=Image.open(path);im.thumbnail((362,514))
            x=10+(j%3)*380;y=24+(j//3)*560
            board.paste(im,(x,y))
            draw.text((x,y-16),f'{lang.upper()} / {start+j+1:02d}',fill='#182a36')
        board.save(TMP/f'contact-{lang}-{start//6+1}.jpg',quality=94)
    print(json.dumps({'language':lang,'pages':len(reader.pages),'bookmarks':len(reader.outline),'screenshots':len(shots),'structural_checks':'passed','visual_review':'skipped' if args.text_only else 'review the contact sheets'}))
metrics_path=TMP/'layout-metrics.json'
if metrics_path.exists():
    metrics=json.loads(metrics_path.read_text())
    print('Smallest body font:',min(row['size'] for row in metrics))
    print('Lowest body endpoint:',min(row['body_top']-row['height'] for row in metrics))
