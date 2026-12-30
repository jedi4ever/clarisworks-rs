# History data

The data behind the project's history visuals. Edit these files, not the code that draws them.

| File | What | Drawn into |
|---|---|---|
| [capabilities.toml](capabilities.toml) | the capability checklist: groups, capabilities, and the steps (time, `partial` or `done`) at which each one landed | the [timelapse](../media/timelapse.gif) and the README's Status table |
| [captions.toml](captions.toml) | the caption under the timelapse's clock (shortened merge subjects) | the timelapse |
| [measurements.toml](measurements.toml) | the measurement series, public page-count matches and milestones | the [progress chart](../media/progress.svg) and the timelapse |

Times are UTC, as `YYYY-MM-DD HH:MM`, taken from the first-parent merge on `main` that landed
the change (`git log --first-parent main`). Private-set series are aggregate counts only.

After editing:

```sh
make history-readme     # README.md Status table (make check fails if it is out of date)
make history-chart      # docs/media/progress.svg
make history-timelapse  # docs/media/timelapse.{mp4,gif,png} (needs ffmpeg, a few minutes)
```

The loaders are `tools/history/capabilities.py` and `tools/history/data.py`; the narrative
with the same numbers is [docs/HISTORY.md](../HISTORY.md).
