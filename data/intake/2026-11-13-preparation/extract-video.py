"""Archive the user evidence and extract native-resolution frames for manual reading.

Run with the bundled Pillow-enabled Python. The FFmpeg wheel lives in tmp, outside
the application dependencies. No audio is exported and the catalogue is not changed.
"""
from pathlib import Path
import hashlib
import json
import shutil
import subprocess
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent
EVIDENCE = ROOT / 'user-evidence'
FRAMES = EVIDENCE / 'frames'
FRAMES.mkdir(parents=True, exist_ok=True)
video_source = Path(r'C:\Users\Alex\AppData\Local\Packages\Microsoft.ScreenSketch_8wekyb3d8bbwe\TempState\Recordings\20261113-2056-28.6056810.mp4')
belt_source = Path(r'C:\Users\Alex\AppData\Local\Temp\codex-clipboard-6d9bb084-c019-4118-9c1c-7a48c09132b9.png')
video = EVIDENCE / 'warlord-accessories-base.mp4'
belt = EVIDENCE / 'warlord-belt-base.png'
shutil.copyfile(video_source, video)
shutil.copyfile(belt_source, belt)
ffmpeg = next((ROOT.parents[2] / 'tmp/warlord-video-runtime/imageio_ffmpeg/binaries').glob('*.exe'))
# Frame n corresponds to timestamp (n-1) seconds, with explicit presentation timestamps.
subprocess.run([str(ffmpeg), '-v', 'error', '-y', '-i', str(video), '-vf', 'fps=1:start_time=0',
                '-an', str(FRAMES / 'frame-%03d.png')], check=True)
paths = sorted(FRAMES.glob('frame-*.png'))
for start in range(0, len(paths), 12):
    group = paths[start:start+12]
    sheet = Image.new('RGB', (954, 4*233), '#eeeeee')
    draw = ImageDraw.Draw(sheet)
    for i, path in enumerate(group):
        im = Image.open(path).convert('RGB')
        im.thumbnail((318,207))
        x, y = (i%3)*318, (i//3)*233
        sheet.paste(im, (x,y+22))
        draw.text((x+3,y+4), f'{int(path.stem.split("-")[1])-1}s / {path.name}', fill='black')
    sheet.save(EVIDENCE / f'video-contact-{start//12+1}.png')
manifest = dict(capture_date='2026-11-13', authority='USER_SUPPLIED_IN_GAME_CAPTURE',
    video=dict(path='user-evidence/'+video.name, sha256=hashlib.sha256(video.read_bytes()).hexdigest(),
               bytes=video.stat().st_size, width=954, height=620, fps=30, duration_seconds=50.8),
    equipment_photo=dict(path='user-evidence/'+belt.name, sha256=hashlib.sha256(belt.read_bytes()).hexdigest()),
    extraction=dict(operation='DECODE_VIDEO_FRAMES_TO_PNG', audio_exported=False, resized=False,
                    frame_interval_seconds=1, count=len(paths), tool='FFmpeg from imageio-ffmpeg 0.8.1'),
    frames=[dict(path='user-evidence/frames/'+p.name, sampled_second=int(p.stem.split('-')[1])-1,
                 sha256=hashlib.sha256(p.read_bytes()).hexdigest()) for p in paths])
(EVIDENCE / 'video-manifest.json').write_text(json.dumps(manifest, indent=2)+'\n', encoding='utf-8')
print(json.dumps(dict(frames=len(paths), path=str(EVIDENCE))))
