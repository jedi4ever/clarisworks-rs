# 0005. Find text frames by scanning DSET tags

Status: accepted (2026-12-29)

## Context

libmwaw walks zones sequentially from the document header, which needs the version-specific DocHeader/DocInfo/style layouts decoded first. Old File Viewer instead validates candidate zones strictly.

## Decision

Scan the file for every `DSET` tag and accept a text frame only when all of its checks pass: zone kind 1, zone size in range, four length-prefixed blocks, descriptors exactly 10 × chunk count with advancing offsets, chunk lengths equal to their descriptors, and joined text = character count + one final NUL.

## Consequences

Text extraction works before the rest of the zone graph is understood, and false positives are practically excluded by the chained checks. The sequential walk is still needed later for zones without such strong self-checks (graphics groups, styles).
