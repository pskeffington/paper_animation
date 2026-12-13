"""Local manuscript animation dashboard; deterministic workers, not LLM agents."""
import argparse
import hashlib
import json
import os
import re
import secrets
import shutil
import subprocess
import threading
import time
import uuid
import wave
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import unquote, urlsplit

from PIL import Image, ImageDraw, ImageFont

STAGES = ('Ingestion', 'Evidence', 'Storyboard', 'Review', 'Narration', 'Rendering', 'Composition', 'QA')
LIMIT = 10 * 1024 * 1024
W, H, FPS = 1280, 720, 24
TOKEN = secrets.token_urlsafe(24)
ROOT = Path(os.environ.get('PAPER_ANIMATION_JOBS', str(Path.home() / '.paper_animation' / 'jobs'))).resolve()
JOBS = {}
LOCK = threading.RLock()


def save_json(path, value):
    tmp = path.with_suffix(path.suffix + '.tmp')
    tmp.write_text(json.dumps(value, indent=2, ensure_ascii=False), encoding='utf-8')
    tmp.replace(path)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def event(job, stage, state, message):
    with LOCK:
        if stage:
            job['stages'][stage] = state
        job['events'].append({'time': time.strftime('%H:%M:%S'), 'stage': stage or 'System', 'state': state, 'message': message})
        save_json(ROOT / job['id'] / 'state.json', job)


def tool(*names):
    for name in names:
        path = shutil.which(name)
        if path:
            return path
    raise RuntimeError('Missing executable: ' + ' or '.join(names))


def run(args, directory, timeout=90):
    result = subprocess.run(args, cwd=directory, capture_output=True, timeout=timeout, check=False)
    if result.returncode:
        raise RuntimeError(f'{Path(args[0]).name} exited {result.returncode}: ' + result.stderr.decode(errors='replace')[-1000:])
    return result.stdout


def create_job(name, data):
    suffix = Path(name).suffix.lower()
    if suffix not in ('.pdf', '.txt', '.md') or not data or len(data) > LIMIT:
        raise ValueError('Upload a PDF, TXT or Markdown file, at most 10 MiB.')
    if suffix == '.pdf' and not data.startswith(b'%PDF-'):
        raise ValueError('Invalid PDF header.')
    ident = uuid.uuid4().hex
    directory = ROOT / ident
    directory.mkdir(parents=True, mode=0o700)
    (directory / ('source' + suffix)).write_bytes(data)
    job = {'id': ident, 'name': Path(name).name[:200], 'source': 'source' + suffix, 'status': 'processing', 'stages': dict.fromkeys(STAGES, 'queued'), 'events': [], 'scenes': []}
    with LOCK:
        JOBS[ident] = job
        event(job, None, 'running', 'Job created; local deterministic workers dispatched.')
    threading.Thread(target=prepare, args=(job,), daemon=True).start()
    return ident


def fail(job, stage, error):
    with LOCK:
        job['status'] = 'failed'
        event(job, stage, 'failed', str(error)[:1200])


def prepare(job):
    directory = ROOT / job['id']
    stage = 'Ingestion'
    try:
        event(job, stage, 'running', 'Extracting source text; recording document hash.')
        source = directory / job['source']
        if source.suffix == '.pdf':
            raw = run([tool('pdftotext'), '-layout', source.name, '-'], directory, 30).decode('utf-8', errors='replace')
            pages = raw.split('\f')
        else:
            pages = [source.read_text(encoding='utf-8')]
        if not any(p.strip() for p in pages):
            raise ValueError('No extractable text. OCR is not implemented.')
        save_json(directory / 'document.json', {'sha256': sha(source), 'pages': [{'number': i+1, 'text': p} for i, p in enumerate(pages) if p.strip()]})
        event(job, stage, 'done', f'Extracted {sum(bool(p.strip()) for p in pages)} text page(s).')
        stage = 'Evidence'
        event(job, stage, 'running', 'Selecting source text excerpts with normalized whitespace, not generating claims.')
        excerpts = []
        for i, page in enumerate(pages):
            for para in re.split(r'\n\s*\n', page):
                clean = ' '.join(para.split())
                if len(clean) < 60:
                    continue
                sentences = re.split(r'(?<=[.!?])\s+', clean)
                for sentence in sentences:
                    if 60 <= len(sentence) <= 250:
                        excerpts.append({'id': f'C{len(excerpts)+1:02}', 'text': sentence, 'page': i+1})
                        if len(excerpts) >= 4:
                            break
                if len(excerpts) >= 4:
                    break
            if len(excerpts) >= 4:
                break
        if not excerpts:
            raise ValueError('No usable complete excerpt found. Supply a text-based manuscript with 60-250 character sentences.')
        save_json(directory / 'claims.json', excerpts)
        event(job, stage, 'done', f'Selected {len(excerpts)} source-linked draft excerpt(s); human review required.')
        stage = 'Storyboard'
        event(job, stage, 'running', 'Building source-linked animatic scene plan.')
        scenes = [{'id': f'S{i+1:02}', 'claim_id': c['id'], 'text': c['text'], 'page': c['page']} for i, c in enumerate(excerpts)]
        save_json(directory / 'storyboard.json', scenes)
        with LOCK:
            job['scenes'] = scenes
            event(job, stage, 'done', f'{len(scenes)} text scenes compiled.')
            job['status'] = 'review'
            event(job, 'Review', 'waiting', 'Review excerpts and their source pages before approving preview rendering.')
    except Exception as error:
        fail(job, stage, error)


def approve(job):
    with LOCK:
        if job['status'] != 'review':
            raise ValueError('Only a job awaiting review can be approved.')
        job['status'] = 'processing'
        event(job, 'Review', 'done', 'Operator approved these excerpts for a draft animatic; not scientific release approval.')
    threading.Thread(target=produce, args=(job,), daemon=True).start()


def font(size):
    try:
        return ImageFont.truetype('DejaVuSans.ttf', size)
    except OSError:
        return ImageFont.load_default(size=size)


def wrap(text, draw, face, max_width):
    lines, line = [], ''
    for word in text.split():
        candidate = (line + ' ' + word).strip()
        if draw.textlength(candidate, font=face) > max_width and line:
            lines.append(line)
            line = word
        else:
            line = candidate
    if line:
        lines.append(line)
    return '\n'.join(lines)


def card(scene, index, total, path):
    image = Image.new('RGB', (W, H), '#102030')
    draw = ImageDraw.Draw(image)
    draw.rectangle((0, 0, W, 7), fill='#4bd6bc')
    draw.text((80, 65), 'PAPER / ANIMATION', font=font(23), fill='#4bd6bc')
    draw.text((80, 136), f'EXCERPT {index+1:02} / {total:02}', font=font(28), fill='#9bb2c6')
    face = font(43)
    body = wrap(scene['text'], draw, face, 1100)
    while draw.multiline_textbbox((0, 0), body, font=face, spacing=14)[3] > 390 and face.size > 24:
        face = font(face.size-2)
        body = wrap(scene['text'], draw, face, 1100)
    draw.multiline_text((80, 218), body, font=face, spacing=14, fill='#f4f8fc')
    draw.text((80, 645), f"Source page {scene['page']}  |  {scene['claim_id']}  |  Draft text animatic", font=font(21), fill='#9bb2c6')
    draw.rectangle((80, 687, 1200, 691), fill='#29465d')
    draw.rectangle((80, 687, 80 + 1120*(index+1)/total, 691), fill='#4bd6bc')
    image.save(path)


def cue_time(seconds, separator):
    ms = round(seconds * 1000)
    return f'{ms//3600000:02}:{ms//60000%60:02}:{ms//1000%60:02}{separator}{ms%1000:03}'


def produce(job):
    directory = ROOT / job['id']
    stage = 'Narration'
    try:
        event(job, stage, 'running', 'Synthesizing local narration for approved excerpts.')
        voice, ffmpeg, probe = tool('espeak-ng', 'espeak'), tool('ffmpeg'), tool('ffprobe')
        durations = []
        for i, scene in enumerate(job['scenes']):
            text = f'scene{i}.txt'
            (directory / text).write_text(scene['text'], encoding='utf-8')
            run([voice, '-s', '155', '-f', text, '-w', f'scene{i}.wav'], directory)
            with wave.open(str(directory / f'scene{i}.wav'), 'rb') as audio:
                durations.append(audio.getnframes() / audio.getframerate())
            event(job, stage, 'running', f'Narration {i+1}/{len(job["scenes"])} synthesized.')
        event(job, stage, 'done', 'Narration audio measured.')
        stage = 'Rendering'
        event(job, stage, 'running', 'Rendering actual animated text previews (not molecular simulations).')
        for i, scene in enumerate(job['scenes']):
            card(scene, i, len(job['scenes']), directory / f'scene{i}.png')
            run([ffmpeg, '-nostdin', '-y', '-loglevel', 'error', '-loop', '1', '-framerate', str(FPS), '-i', f'scene{i}.png', '-i', f'scene{i}.wav', '-vf', 'fade=t=in:d=0.35', '-t', str(durations[i]), '-c:v', 'libx264', '-preset', 'ultrafast', '-pix_fmt', 'yuv420p', '-c:a', 'aac', '-ar', '44100', '-ac', '1', f'scene{i}.mp4'], directory)
            event(job, stage, 'running', f'Rendered scene {i+1}/{len(job["scenes"])}.')
        event(job, stage, 'done', 'All draft scene clips rendered.')
        stage = 'Composition'
        event(job, stage, 'running', 'Composing clips and timed caption tracks.')
        (directory / 'concat.txt').write_text(''.join(f"file 'scene{i}.mp4'\n" for i in range(len(durations))), encoding='utf-8')
        run([ffmpeg, '-nostdin', '-y', '-loglevel', 'error', '-f', 'concat', '-safe', '1', '-i', 'concat.txt', '-c', 'copy', 'video.mp4'], directory)
        start, srt, vtt = 0.0, [], ['WEBVTT\n\n']
        for i, (scene, duration) in enumerate(zip(job['scenes'], durations)):
            end = start + duration
            srt.append(f'{i+1}\n{cue_time(start, ",")} --> {cue_time(end, ",")}\n{scene["text"]}\n\n')
            vtt.append(f'{cue_time(start, ".")} --> {cue_time(end, ".")}\n{scene["text"]}\n\n')
            start = end
        (directory / 'captions.srt').write_text(''.join(srt), encoding='utf-8')
        (directory / 'captions.vtt').write_text(''.join(vtt), encoding='utf-8')
        event(job, stage, 'done', 'MP4 and caption tracks written.')
        stage = 'QA'
        event(job, stage, 'running', 'Checking actual media streams and full decode.')
        info = json.loads(run([probe, '-v', 'error', '-show_streams', '-show_format', '-of', 'json', 'video.mp4'], directory))
        video = next((s for s in info['streams'] if s['codec_type'] == 'video'), {})
        if video.get('width') != W or video.get('height') != H or not any(s['codec_type'] == 'audio' for s in info['streams']):
            raise RuntimeError('Preview stream check failed.')
        run([ffmpeg, '-nostdin', '-v', 'error', '-i', 'video.mp4', '-f', 'null', '-'], directory)
        save_json(directory / 'qa.json', {'decode': 'pass', 'width': W, 'height': H, 'video_sha256': sha(directory / 'video.mp4'), 'duration_seconds': float(info['format']['duration']), 'human_scientific_review': 'pending', 'human_audio_review': 'pending', 'scope': '720p excerpt animatic only'})
        with LOCK:
            job['status'] = 'preview'
            event(job, stage, 'done', 'Media decode passed. Draft preview available; scientific and playback review still required.')
    except Exception as error:
        fail(job, stage, error)


class Handler(BaseHTTPRequestHandler):
    def reply(self, status, data, content_type='application/json; charset=utf-8'):
        if not isinstance(data, bytes):
            data = json.dumps(data).encode()
        self.send_response(status)
        self.send_header('Content-Type', content_type)
        self.send_header('Content-Length', str(len(data)))
        self.send_header('Cache-Control', 'no-store')
        self.send_header('X-Content-Type-Options', 'nosniff')
        self.send_header('Content-Security-Policy', "default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; frame-ancestors 'none'")
        self.end_headers()
        try:
            self.wfile.write(data)
        except (BrokenPipeError, ConnectionResetError):
            pass

    def local(self):
        return self.headers.get('Host', '') in (f'127.0.0.1:{self.server.server_port}', f'localhost:{self.server.server_port}')

    def do_GET(self):
        if not self.local():
            return self.reply(403, {'error': 'Local host only.'})
        path = urlsplit(self.path).path
        if path == '/':
            page = Path(__file__).with_name('web').joinpath('index.html').read_text(encoding='utf-8').replace('__TOKEN__', TOKEN)
            return self.reply(200, page.encode(), 'text/html; charset=utf-8')
        if path == '/api/jobs':
            with LOCK:
                return self.reply(200, list(JOBS.values()))
        match = re.fullmatch(r'/api/jobs/([0-9a-f]{32})/(video.mp4|captions.vtt|captions.srt|storyboard.json|claims.json|document.json|qa.json)', path)
        if match and match[1] in JOBS:
            with LOCK:
                job = JOBS[match[1]]
                if job['status'] != 'preview' and match[2] not in ('storyboard.json', 'claims.json', 'document.json'):
                    return self.reply(409, {'error': 'Preview is not complete.'})
            file = ROOT / match[1] / match[2]
            if file.is_file():
                if file.suffix == '.mp4':
                    return self.send_video(file)
                types = {'.mp4': 'video/mp4', '.vtt': 'text/vtt', '.srt': 'text/plain', '.json': 'application/json'}
                return self.reply(200, file.read_bytes(), types[file.suffix])
        return self.reply(404, {'error': 'Not found.'})

    def send_video(self, file):
        size = file.stat().st_size
        start, end, status = 0, size-1, 200
        requested = self.headers.get('Range')
        if requested:
            match = re.fullmatch(r'bytes=(\d*)-(\d*)', requested)
            if match and (match[1] or match[2]):
                if match[1]:
                    start = int(match[1])
                    end = min(end, int(match[2])) if match[2] else end
                else:
                    start = max(0, size-int(match[2]))
            else:
                start = size
            if start >= size or end < start:
                self.send_response(416)
                self.send_header('Content-Range', f'bytes */{size}')
                self.send_header('Content-Length', '0')
                self.end_headers()
                return
            status = 206
        self.send_response(status)
        self.send_header('Content-Type', 'video/mp4')
        self.send_header('Accept-Ranges', 'bytes')
        self.send_header('Content-Length', str(end-start+1))
        self.send_header('Cache-Control', 'no-store')
        self.send_header('X-Content-Type-Options', 'nosniff')
        if status == 206:
            self.send_header('Content-Range', f'bytes {start}-{end}/{size}')
        self.end_headers()
        try:
            with file.open('rb') as stream:
                stream.seek(start)
                remaining = end-start+1
                while remaining:
                    chunk = stream.read(min(65536, remaining))
                    if not chunk:
                        break
                    self.wfile.write(chunk)
                    remaining -= len(chunk)
        except (BrokenPipeError, ConnectionResetError):
            pass

    def do_POST(self):
        if not self.local() or not secrets.compare_digest(self.headers.get('X-Paper-Token', ''), TOKEN):
            return self.reply(403, {'error': 'Invalid local request token.'})
        try:
            path = urlsplit(self.path).path
            if path == '/api/jobs':
                length = int(self.headers.get('Content-Length', '0'))
                if not 0 < length <= LIMIT:
                    raise ValueError('Upload limit is 10 MiB.')
                name = unquote(self.headers.get('X-Filename', 'source.txt'))
                return self.reply(201, {'id': create_job(name, self.rfile.read(length))})
            match = re.fullmatch(r'/api/jobs/([0-9a-f]{32})/approve', path)
            if match and match[1] in JOBS:
                approve(JOBS[match[1]])
                return self.reply(202, {'status': 'processing'})
            return self.reply(404, {'error': 'Not found.'})
        except (ValueError, OSError) as error:
            return self.reply(400, {'error': str(error)})


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--port', type=int, default=8765)
    args = parser.parse_args()
    ROOT.mkdir(parents=True, exist_ok=True, mode=0o700)
    server = ThreadingHTTPServer(('127.0.0.1', args.port), Handler)
    print(f'Paper Animation: http://127.0.0.1:{server.server_port}', flush=True)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        server.server_close()


if __name__ == '__main__':
    main()
