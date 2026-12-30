"""Tests of scripts/fetch.py against a site of its own, on this machine."""
import contextlib, http.server, io, threading, unittest, urllib.error

from fetch import fetch


class Site(http.server.BaseHTTPRequestHandler):
    """Answers with each of `answers` in turn: a status, or None to drop the connection."""

    answers = []

    def do_GET(self):
        status = Site.answers.pop(0)
        if status is None:
            self.close_connection = True
            return
        self.send_response(status)
        self.end_headers()
        self.wfile.write(b"here")

    def log_message(self, *args):
        pass


class Fetch(unittest.TestCase):
    def setUp(self):
        self.site = http.server.HTTPServer(("127.0.0.1", 0), Site)
        threading.Thread(target=self.site.serve_forever, daemon=True).start()
        self.addCleanup(self.site.server_close)
        self.addCleanup(self.site.shutdown)

    def ask(self, *answers):
        Site.answers = list(answers)
        with contextlib.redirect_stderr(io.StringIO()):
            return fetch(f"http://127.0.0.1:{self.site.server_port}/", "ruin-test", waits=(0, 0))

    def test_asks_again_when_the_connection_drops_or_the_site_has_trouble(self):
        self.assertEqual(self.ask(None, 503, 200), b"here")

    def test_gives_up_in_the_end(self):
        with self.assertRaises(OSError):
            self.ask(None, None, None)

    def test_a_page_that_is_not_there_is_an_answer(self):
        with self.assertRaises(urllib.error.HTTPError) as e:
            self.ask(404, 200)
        self.assertEqual(e.exception.code, 404)
        e.exception.close()
        self.assertEqual(Site.answers, [200], "it asked once")


if __name__ == "__main__":
    unittest.main()
