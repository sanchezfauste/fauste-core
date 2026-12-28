# Analysis (`fc-analysis`)

What an audio file is like, to show it and to propose settings for it. It is
for a thread of low priority: it reads the whole file, allocates and uses the
disk. It has no threads of its own; the application decides when and how many.

| Item | What |
|---|---|
| `analyse` | Reads a `FileDecoder` to its end and gives an `Analysis`. It asks between blocks whether to go on |
| `Analysis` | The `Envelope`, the loudness (`fc_dsp::loudness`), and the `damage` if the reading ended before the file |
| `EnvelopeBuilder` | The same envelope from blocks that the application has already |
| `Envelope::between` | What to draw between two moments: the lowest and highest sample and the level |
| `Envelope::audible` | From where to where it sounds, for a threshold and a margin |
| `Cache`, `Key` | What was found out, on disk |

## The envelope

Each stretch of `bucket_ms` holds the lowest and highest sample of **either**
channel and the level (RMS) of both. The sum of the channels is not used: with
one channel against the other it is silence, and the listener hears it. A
stretch takes 6 bytes, so with 5 ms an hour takes 4.3 MB. An application that
only draws can keep less.

`audible` looks at the furthest sample of each stretch, so it never leaves out
one that reaches the threshold. A file that never reaches it gives `None`.

## Damaged files

If the reading fails after some sound, the analysis is of what could be read,
with the reason in `damage`. If it fails at the start it is an error.

## The cache

- A key is the path (resolved), the size, the time to the nanosecond, the
  version and what was asked. A file that changes has another key.
- `version` belongs to the application: raise it when the type that is kept
  changes, or the way to find it out.
- Entries are `v<version>-<hash>.bin`, in `postcard`, with the whole key
  inside, so two files with the same hash are never confused.
- `sweep` deletes other versions, what was left half written and what was used
  least recently. Call it once, before anything is stored: two processes that
  share the folder could delete the unfinished file of each other, which only
  loses that entry.
- Any error means "it is not there". The application analyses again.

Tests: `crates/fc-analysis/tests/it/`.
