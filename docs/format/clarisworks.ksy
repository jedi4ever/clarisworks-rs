meta:
  id: clarisworks
  title: ClarisWorks / AppleWorks 1-6 document (the parts clarisworks-rs reads)
  application: ClarisWorks 1-5, AppleWorks 5-6 (Mac OS and Windows)
  file-extension: [cwk, cws]
  xref:
    pronom: [fmt/736, fmt/737, fmt/744, fmt/749]
  license: MIT OR Apache-2.0
  endian: be
doc: |
  A partial, machine-readable description of the ClarisWorks/AppleWorks `BOBO` format,
  written from the notes in docs/format/ (each fact there names its source). It covers the
  file header, the end table (ETBL) that generations 4-6 put at the end of the file, the saved
  preview (SNAP) it points to, and the text DSET zone with its trailing blocks.

  Text zones are not listed in the end table; a reader finds them by scanning for the `DSET`
  tag and parsing `text_zone` at each hit (ADR 0005). Checks that Kaitai cannot express (the
  descriptor logical offsets advance; the joined chunks end with the one final NUL) are done
  by tools/spec/check_ksy.py and by the Rust parser.

  Checked against the sample corpus by `make ksy-check` (needs Java and the Kaitai Struct
  compiler; not part of `make check`).
seq:
  - id: generation
    type: u1
    doc: 1 = ClarisWorks 1, 2 or 3 = ClarisWorks 2-3, 4, 5, 6 = AppleWorks 6.
  - id: header_unknown
    size: 3
  - id: signature
    contents: BOBO
instances:
  kind_offset:
    value: |
      generation == 1 ? 242 :
      generation <= 3 ? 248 :
      generation == 4 ? 256 :
      generation == 5 ? 268 : 278
  kind:
    pos: kind_offset
    type: u1
    enum: document_kind
  has_end_table:
    value: generation >= 4 and _io.size >= 44
    doc: corpus - every generation 4-6 file (332) has one; generations 1-2 (17) have none.
  ofs_end_table:
    pos: _io.size - 20
    type: u4
    if: has_end_table
    doc: The last end-table entry is the table's own offset, 20 bytes before the end of file.
  end_table:
    pos: ofs_end_table
    type: end_table
    if: has_end_table
types:
  end_table:
    doc: Tail directory; its body reaches exactly to the end of the file.
    seq:
      - id: tag
        contents: ETBL
      - id: len_body
        type: u4
        valid:
          expr: _ >= 16 and (_ - 16) % 8 == 0
      - id: entries
        type: end_table_entry
        repeat: expr
        repeat-expr: (len_body - 16) / 8
      - id: end_marker
        contents: [0xff, 0xfe, 0xfd, 0xfc, 0xfb, 0xfa, 0xf9, 0xf8, 0xf0, 0xf1, 0xf2, 0xf3]
      - id: tail_word
        type: u4
        doc: f4f5f6f7 in 289 of 332 corpus files, another value in the rest; meaning unknown.
  end_table_entry:
    seq:
      - id: tag
        type: str
        size: 4
        encoding: ASCII
      - id: ofs_zone
        type: u4
    instances:
      zone_tag:
        pos: ofs_zone
        type: str
        size: 4
        encoding: ASCII
        doc: corpus - always equals `tag`.
      snap:
        pos: ofs_zone
        type: snap_zone
        if: tag == "SNAP"
  snap_zone:
    doc: The preview picture the application saved (QuickDraw PICT without its 512-byte header).
    seq:
      - id: tag
        contents: SNAP
      - id: len_entry
        type: u4
        valid:
          expr: _ == len_picture + 5
      - id: reserved
        contents: [0]
      - id: len_picture
        type: u4
      - id: picture
        size: len_picture
  text_zone:
    doc: A text DSET zone (body, header, footer, footnote, text box, table cell).
    seq:
      - id: tag
        contents: DSET
      - id: len_zone
        type: u4
        valid:
          min: 30
      - id: num_children
        type: u2
      - id: selection_start
        type: u4
      - id: selection_end
        type: u4
      - id: text_type
        type: u1
        doc: High nibble = position (0 body, 2 header, 4 footer, 6 footnote, 8 frame, 0xe table).
      - id: reserved1
        type: u1
      - id: zone_kind
        type: u1
        valid: 1
      - id: reserved2
        type: u1
      - id: zone_id
        type: u2
      - id: unknown
        type: u2
      - id: father_id
        type: u2
      - id: num_chars
        type: u4
      - id: num_chunks
        type: u2
      - id: num_paragraph_runs
        type: u2
      - id: num_char_runs
        type: u2
      - id: rest_of_zone
        size: len_zone - 30
        doc: Child entries (one per column/page) at the end; not decoded.
      - id: paragraph_runs
        type: block
      - id: char_runs
        type: block
      - id: tokens
        type: block
      - id: len_descriptors
        type: u4
        valid:
          expr: _ == num_chunks * 10
      - id: descriptors
        type: chunk_descriptor
        repeat: expr
        repeat-expr: num_chunks
      - id: chunks
        type: chunk(descriptors[_index].len_text)
        repeat: expr
        repeat-expr: num_chunks
  block:
    seq:
      - id: len_body
        type: u4
      - id: body
        size: len_body
  chunk_descriptor:
    seq:
      - id: logical_offset
        type: u4
      - id: len_text
        type: u2
      - id: unknown
        size: 4
  chunk:
    params:
      - id: expected_len
        type: u2
    seq:
      - id: len_text
        type: u4
        valid:
          expr: _ == expected_len
      - id: text
        size: len_text
enums:
  document_kind:
    0: drawing
    1: word_processing
    2: spreadsheet
    3: database
    4: painting
    5: presentation
