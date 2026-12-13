import importlib.util
import json
import shutil
import tempfile
import time
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location('paper_app', Path(__file__).parents[1] / 'app.py')
app = importlib.util.module_from_spec(spec)
spec.loader.exec_module(app)


class PipelineTest(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        app.ROOT = Path(self.directory.name)
        app.JOBS.clear()

    def tearDown(self):
        self.directory.cleanup()

    def wait(self, job, expected):
        deadline = time.monotonic() + 90
        while job['status'] == 'processing' and time.monotonic() < deadline:
            time.sleep(.1)
        self.assertEqual(job['status'], expected, job['events'][-1])

    def test_reject_invalid_upload(self):
        with self.assertRaises(ValueError):
            app.create_job('source.exe', b'unsupported')
        with self.assertRaises(ValueError):
            app.create_job('source.pdf', b'not a PDF')

    def test_empty_excerpt_fails(self):
        job = app.JOBS[app.create_job('short.txt', b'Too short.')]
        self.wait(job, 'failed')
        self.assertEqual(job['stages']['Evidence'], 'failed')

    @unittest.skipUnless(shutil.which('ffmpeg') and shutil.which('ffprobe') and (shutil.which('espeak') or shutil.which('espeak-ng')), 'media dependencies unavailable')
    def test_real_preview(self):
        data = (Path(__file__).parents[1] / 'demo.txt').read_bytes()
        job = app.JOBS[app.create_job('demo.txt', data)]
        self.wait(job, 'review')
        self.assertFalse((app.ROOT / job['id'] / 'video.mp4').exists())
        self.assertTrue(all(scene['text'] in ' '.join(data.decode().split()) for scene in job['scenes']))
        app.approve(job)
        self.wait(job, 'preview')
        directory = app.ROOT / job['id']
        self.assertTrue(all(value == 'done' for value in job['stages'].values()))
        self.assertTrue((directory / 'video.mp4').stat().st_size > 0)
        self.assertIn('WEBVTT', (directory / 'captions.vtt').read_text())
        self.assertEqual(json.loads((directory / 'qa.json').read_text())['decode'], 'pass')
        with self.assertRaises(ValueError):
            app.approve(job)


if __name__ == '__main__':
    unittest.main()
