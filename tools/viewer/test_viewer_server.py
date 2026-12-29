"""End-to-end tests: a real viewer server on 127.0.0.1 with the fake cwk."""

import threading
import unittest
import urllib.error
import urllib.request
from argparse import Namespace
from urllib.parse import quote

from cwk_viewer import check_arguments, make_server
from fake_cwk import make_tree


class ServerTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.handle, cls.root, cls.cwk, cache = make_tree()
        arguments = Namespace(root=str(cls.root), cwk=str(cls.cwk), host="127.0.0.1", port=0)
        arguments.cache, arguments.timeout, arguments.workers = str(cache), 5.0, 2
        arguments.log_requests = False
        cls.server = make_server(arguments)
        cls.base = f"http://127.0.0.1:{cls.server.server_address[1]}"
        threading.Thread(target=cls.server.serve_forever, daemon=True).start()

    @classmethod
    def tearDownClass(cls):
        cls.server.shutdown()
        cls.server.server_close()
        cls.handle.cleanup()

    def get(self, path: str, method: str = "GET"):
        request = urllib.request.Request(self.base + path, method=method)
        try:
            with urllib.request.urlopen(request) as response:
                return response.status, response.headers, response.read()
        except urllib.error.HTTPError as error:
            with error:
                return error.code, error.headers, error.read()

    def test_index_lists_documents_with_headers(self):
        status, headers, body = self.get("/")
        self.assertEqual(status, 200)
        self.assertIn("default-src 'none'", headers["Content-Security-Policy"])
        self.assertEqual(headers["X-Content-Type-Options"], "nosniff")
        text = body.decode()
        self.assertIn("Brief &lt;één&gt;.cwk", text)
        self.assertNotIn("secret", text)
        self.assertNotIn("escape.cwk", text)

    def test_search_filters(self):
        text = self.get("/?q=alpha")[2].decode()
        self.assertIn("1 of 3 documents", text)

    def test_file_page_tabs(self):
        page = "/file?p=" + quote("letters/Brief <één>.cwk")
        self.assertIn("kind: WordProcessing", self.get(page)[2].decode())
        self.assertIn("encoding mac-roman: &lt;script&gt;", self.get(page + "&tab=text&enc=mac-roman")[2].decode())
        self.assertIn("<td>&lt;b&gt;</td>", self.get(page + "&tab=tables")[2].decode())
        pictures = self.get(page + "&tab=pictures")[2].decode()
        self.assertIn("doc-preview.png", pictures)
        self.assertIn("one picture kept as PICT", pictures)
        self.assertIn('<iframe class="pdf"', self.get(page + "&tab=pdf")[2].decode())

    def test_broken_document_shows_stderr(self):
        text = self.get("/file?p=letters/1999/broken.cwk&tab=text")[2].decode()
        self.assertIn("exit code 2", text)
        self.assertIn("not a ClarisWorks document", text)

    def test_pdf_json_and_assets(self):
        status, headers, body = self.get("/pdf?p=Alpha.cwk&download=1")
        self.assertEqual((status, headers["Content-Type"]), (200, "application/pdf"))
        self.assertTrue(body.startswith(b"%PDF"))
        self.assertIn("attachment", headers["Content-Disposition"])
        self.assertEqual(self.get("/json?p=Alpha.cwk")[0], 200)
        status, headers, body = self.get("/asset?p=Alpha.cwk&step=images&name=doc-preview.png")
        self.assertEqual((status, headers["Content-Type"]), (200, "image/png"))
        self.assertEqual(self.get("/pdf?p=letters/1999/broken.cwk")[0], 500)

    def test_nothing_outside_root(self):
        for path in (
            "/file?p=../secret.cwk",
            "/file?p=escape.cwk",
            "/file?p=%2Fetc%2Fpasswd",
            "/pdf?p=..%2F..%2Fetc%2Fpasswd",
            "/asset?p=Alpha.cwk&step=images&name=../../stdout.png",
            "/asset?p=Alpha.cwk&step=images&name=stdout",
            "/../../etc/passwd",
            "/notes.txt",
            "/file?p=notes.txt",
            "/file?p=.hidden.cwk",
        ):
            self.assertEqual(self.get(path)[0], 404, path)

    def test_only_get(self):
        self.assertIn(self.get("/", method="POST")[0], (405, 501))
        self.assertIn(self.get("/", method="PUT")[0], (405, 501))

    def test_refuses_any_host_without_flag(self):
        arguments = Namespace(root=str(self.root), cwk=str(self.cwk), host="0.0.0.0", allow_any_host=False)
        self.assertIn("--allow-any-host", check_arguments(arguments) or "")
        arguments.allow_any_host = True
        self.assertIsNone(check_arguments(arguments))


if __name__ == "__main__":
    unittest.main()
