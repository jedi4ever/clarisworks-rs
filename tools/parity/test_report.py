"""Tests of the writer-parity summary (run: python3 -m unittest test_report)."""

import unittest

from report import changes, noise, quantile, worst, writer_summary


def doc(doc_id: str, fines: list[float], census: dict) -> dict:
    pages = [
        {"fine": f, "layout": f / 2, "size_match": True, "ink": 1.0, "colour_pdf": 0, "colour_other": 0} for f in fines
    ]
    return {"id": doc_id, "pages": {"pdf": len(fines), "html": len(fines), "svg": 0}, "html": pages, "census": census}


class ReportTest(unittest.TestCase):
    def test_noise_comes_from_text_only_documents(self):
        docs = [
            doc("f0001", [0.1, 0.2], {"segments": 3}),
            doc("f0002", [0.9], {"segments": 3, "hairlines": 2}),
            doc("f0003", [0.0, 0.3], {"segments": 3, "underline": 1}),
        ]
        self.assertEqual(noise(docs, "html"), [0.1, 0.2, 0.3])
        self.assertEqual(quantile([0.3, 0.1, 0.2], 0.5), 0.2)
        self.assertEqual(worst(docs[1], "html"), 0.9)

    def test_documents_over_the_floor_are_counted_with_their_features(self):
        docs = [doc("f0001", [0.1], {"segments": 1}), doc("f0002", [0.9], {"hairlines": 2})]
        text = "\n".join(writer_summary(docs, "html", None, 5))
        self.assertIn("pages over floor 0.1: 1; documents: 1", text)
        self.assertIn("hairlines             1 /    1", text)
        self.assertIn("0.900 f0002 [hairlines]", text)
        self.assertNotIn("source", text)

    def test_before_and_after_list_documents_that_got_worse(self):
        before = [doc("f0001", [0.5], {}), doc("f0002", [0.1], {})]
        after = [doc("f0001", [0.1], {}), doc("f0002", [0.3], {})]
        text = "\n".join(changes(after, before, "html"))
        self.assertIn("1 better, 1 worse", text)
        self.assertIn("worse +0.200 f0002", text)


if __name__ == "__main__":
    unittest.main()
