# Photo library

A private, offline photo library for your own computer. It will answer one question quickly: **"Show me photos of this person, organized by when they were taken."**

> **Status: early development.** The project setup is done. There is no usable app yet.

## Goals

- **Find people fast.** Open a person and browse their photos by date.
- **Keep photos private.** Photos and face data stay on your computer. No account or internet connection is needed.
- **Never change your originals.** The app reads your existing folders and does not move, rename, edit or delete the photos in them.
- **Let people correct the app.** You can fix a wrong match or date, and your corrections survive a rescan.

## Features

| Feature | Status |
|---|---|
| Project setup and automated checks | Done |
| Import folders without duplicates | Planned |
| Timeline for each person | Planned |
| Photo grid and previews | Planned |
| JPEG, PNG and HEIC support | Planned |
| Offline face recognition | Planned |
| Review, correct and undo face matches | Planned |

Videos are not supported in the first version. The app will count the ones it skips and tell you.

## Platforms

The first release targets macOS on Apple silicon. Windows comes next, then Linux. The code is checked on all three.

## Build from source

You need Git, a C/C++ toolchain and Rust. See the [setup guide](docs/SETUP.md).

~~~sh
cargo test --workspace --locked
cargo run -p photo-cli
~~~

At this stage the program only prints its version.

## Design decisions

Notes on the main technical choices are in [docs/decisions](docs/decisions/).

## License

No license has been chosen yet, so all rights are reserved for now.

"Photo library" is a temporary name.
