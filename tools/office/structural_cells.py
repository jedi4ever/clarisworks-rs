"""Cell values of an exported workbook against `cwk table`'s CSV (structural.py, ADR 0078).

The CSV holds the values as ClarisWorks shows them (formatted numbers, spreadsheet dates in
their format, database dates as YYYY-MM-DD); the workbook holds typed values. A cell matches
when the text is equal, or the number is equal after dropping currency, grouping and percent
signs, or the date is the same day; every other cell is a mismatch with a reason.
"""

import csv
import datetime
import io
import re
from pathlib import Path

import openpyxl

DATE_FORMATS = ("%Y-%m-%d", "%m/%d/%y", "%m/%d/%Y", "%B %d, %Y", "%B %d, %y", "%a, %b %d %y", "%A, %B %d %Y")
NUMBER = re.compile(r"^\(?-?[$£€]?-?[\d,]*\.?\d+(?:[eE][+-]?\d+)?%?\)?$")


def number_of(text: str) -> float | None:
    """The number a formatted cell text shows, or None."""
    text = text.strip()
    if not NUMBER.match(text):
        return None
    negative = text.startswith("(") or "-" in text
    digits = re.sub(r"[^\d.eE+]", "", text.replace("e-", "E-"))
    try:
        value = float(digits.replace("E-", "e-"))
    except ValueError:
        return None
    if text.rstrip(")").endswith("%"):
        value /= 100
    return -value if negative else value


def date_of(text: str) -> datetime.date | None:
    """The day a date text shows, or None."""
    for pattern in DATE_FORMATS:
        try:
            return datetime.datetime.strptime(text.strip(), pattern).date()
        except ValueError:
            continue
    return None


def classify_date(expected: str, value: datetime.date | datetime.time) -> str | None:
    """A date or time cell against its shown text."""
    day = value.date() if isinstance(value, datetime.datetime) else value
    shown = date_of(expected)
    if isinstance(day, datetime.time) or shown is None:
        return "date or time shown differently"
    return None if shown == day else "different date"


def classify_number(expected: str, value: float) -> str | None:
    """A number cell against its shown text (within the shown decimals)."""
    shown = number_of(expected)
    if shown is None:
        return "number shown as text in CSV"
    scale = max(abs(shown), abs(value), 1e-12)
    digits = len(expected.split(".")[1].rstrip("%)")) if "." in expected else 0
    tolerance = max(0.5 * 10**-digits, 1e-9 * scale)
    return None if abs(shown - value) <= tolerance else "different number"


def classify(expected: str, value: object) -> str | None:
    """None when the cell matches, else the reason it does not."""
    if value is None or (isinstance(value, str) and value.strip() == ""):
        return None if expected.strip() == "" else "missing in xlsx"
    if expected.strip() == "":
        return "extra in xlsx"
    if isinstance(value, bool):
        shown = expected.strip().upper()
        return None if shown in {"TRUE", "FALSE"} and (shown == "TRUE") == value else "logical"
    if isinstance(value, datetime.datetime | datetime.date | datetime.time):
        return classify_date(expected, value)
    if isinstance(value, int | float):
        return classify_number(expected, float(value))
    return None if str(value).strip() == expected.strip() else "different text"


def compare_sheet(out: Path, doc_id: str, kind: str) -> dict:
    """Opens the workbook with openpyxl and compares its main sheet with the CSV."""
    path = out / "xlsx" / f"{doc_id}.xlsx"
    try:
        book = openpyxl.load_workbook(path, data_only=True)
        openpyxl.load_workbook(path)
    except Exception as error:  # noqa: BLE001 - any failure to read counts
        return {"id": doc_id, "read": False, "error": str(error)[:200]}
    name = "Database" if kind == "Database" else "Spreadsheet"
    csv_path = out / "csv" / f"{doc_id}.csv"
    if name not in book.sheetnames or not csv_path.exists():
        return {"id": doc_id, "read": True, "cells": 0, "matched": 0, "reasons": {}}
    sheet = book[name]
    rows = list(csv.reader(io.StringIO(csv_path.read_text(errors="replace"))))
    cells, matched, reasons = 0, 0, {}
    for r, row in enumerate(rows, 1):
        for c, expected in enumerate(row, 1):
            value = sheet.cell(row=r, column=c).value
            if expected.strip() == "" and (value is None or (isinstance(value, str) and value.strip() == "")):
                continue
            cells += 1
            reason = classify(expected, value)
            if reason is None:
                matched += 1
            else:
                reasons[reason] = reasons.get(reason, 0) + 1
    return {"id": doc_id, "read": True, "cells": cells, "matched": matched, "reasons": reasons}
