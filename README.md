# mnamer

<img src="assets/logo.png" alt="mnamer" width="450">

`mnamer` (**m**edia re**namer**) is a configurable Rust media organization utility. It parses media
filenames, looks up missing metadata, and moves, copies, or links files into consistent library
layouts.

Movie metadata comes from [TMDb](https://www.themoviedb.org/) or
[OMDb](https://www.omdbapi.com/). Episode metadata comes from
[TVmaze](https://www.tvmaze.com/).

## Documentation

💾 **Installation**

Install the latest v3 development build from crates.io with Rust 1.97 or newer:

```bash
cargo install mnamer --version '>=3.0.0-dev1, <3.0.0' --locked
```

To build the development branch from source with its pinned toolchain, install
[mise](https://mise.jdx.dev/) and run:

```bash
git clone --branch v3 https://github.com/jkwill87/mnamer.git
cd mnamer
mise install
mise x -- cargo install --locked --path .
```

For development, run `mise x -- cargo run -- help`.

Successful pushes to `v3` publish `3.0.0-devN` development prereleases on
[crates.io](https://crates.io/crates/mnamer), where `N` is the number of first-parent commits since
the first Rust v3 commit. After the `v3.0.0` release, pushes to `main` publish `3.0.1-devN`, counting
first-parent commits since the latest stable tag. A commit at the stable tag does not publish a
`dev0` build, and reruns skip versions that already exist.

Pushing a stable `vMAJOR.MINOR.PATCH` tag publishes that exact release version. Publishing runs only
after lint and tests pass; the registry credential is stored in the `CARGO_REGISTRY_TOKEN` GitHub
Actions secret.

🤖 **Automation**

Use `--test` to resolve metadata and validate destinations without changing files. Use `--batch`
to select the highest-ranked match without prompting; `--json` implies batch mode.

```bash
mnamer move Downloads/ --recursive --test
mnamer copy Downloads/ --recursive --batch
mnamer hardlink Downloads/ --recursive --batch
mnamer symlink Downloads/ --recursive --batch
```

| Action     | Result                                                    |
| ---------- | --------------------------------------------------------- |
| `move`     | Moves each source; supports `--overwrite`                 |
| `copy`     | Copies each source; supports `--overwrite`                |
| `hardlink` | Creates a same-volume hard link and retains the source     |
| `symlink`  | Creates a symbolic link and retains the source             |

On Windows, `hardlink` and `symlink` are unavailable and omitted from CLI help; use `move` or
`copy` instead.

Every action checks all destinations before writing. Link actions never overwrite. Batch provider
misses remain unmatched unless `--allow-guess` is set.

mnamer reads provider IDs from tags such as `Avatar (2009) {tmdb-19995}.mkv`,
`Avatar (2009) [imdbid-tt0499549].mkv`, and `Firefly {tvmaze-180}/Season 01/Firefly.S01E01.mkv`.
For TMDb, IMDb, and TVmaze, both `{provider-ID}` and `[providerid-ID]` are recognized.
The filename takes precedence over the nearest tagged folder. An explicit `--id` overrides both.

Exit codes are `0` for success or no media, `1` for partial or failed processing, `2` for CLI or
configuration errors, and `130` when interrupted.

✍️ **Formatting**

Set filename and directory templates in `mnamer.toml` or with `--movie-format`,
`--episode-format`, `--movie-directory`, and `--episode-directory`.

```toml
[movie]
format = "{{ name }} ({{ year }}).{{ extension }}"
directory = "/media/movies/{{ name | first }}"

[episode]
format = "{{ series }} - S{{ season | pad: 2 }}E{{ episode | pad: 2 }} - {{ title }}.{{ extension }}"
directory = "/media/tv/{{ series }}"
```

Templates use [Upon](https://docs.rs/upon). Common values include `name`, `series`, `title`,
`year`, `season`, `episode`, `episodes`, `date`, `quality`, `language`, `extension`, and
provider IDs. `pad` zero-pads numbers and `first` returns the first character.

Use `--lowercase` for lowercase paths or `--scene` for scene-style names.

🌐 **Internationalization**

Use `--language <LANG>` or `matching.language` to select the provider and template language.
Language names and ISO 639 codes are accepted. TMDb supports localized responses.

Subtitle files in SRT, IDX/SUB, ASS, SSA, and VTT formats are grouped with their video. Language
markers are normalized to two-letter codes, and numeric tracks plus `forced`, `sdh`, and
`commentary` are retained, for example `.en.2.forced.srt`. Text subtitles without a language
marker can be detected from their contents; unresolved subtitles are prompted for interactively
or skipped in batch mode.

🧰 **Settings**

```text
A media file renaming and organization utility.

Usage: mnamer [OPTIONS] <COMMAND>

Commands:
  move      Rename media files, moving them to their target locations
  copy      Rename media files, copying them to their target locations
  hardlink  Create hard links at target locations, keeping source files in place
  symlink   Create symbolic links at target locations, keeping source files in place
  config    Inspect, validate, or initialize `mnamer.toml`
  cache     Inspect or clear the provider-response cache
  provider  List or verify metadata providers
  help      Print this message or the help of the given subcommand(s)
  version   Display the running mnamer version

Options:
      --config <PATH>  Use one explicit `mnamer.toml` file
      --json           Emit one structured JSON document
  -v, --verbose...     Increase diagnostic verbosity; may be repeated
```

Run `mnamer help <command>` for the complete options.

Configuration is loaded from the first match: an explicit `--config` path, the nearest
`mnamer.toml`, the OS-native configuration directory, or built-in defaults. Files are not
layered, and unknown settings are errors.

Use `mnamer config init` to create a documented starter file. `config show`, `config validate`,
and `config path` inspect the active configuration. Provider keys can be set under `[api_keys]`
or via `API_KEY_TMDB` and `API_KEY_OMDB`. TVmaze requires no key. Successful
responses are cached for six days by default.

## Contributions

Contributions and bug reports are welcome. Please
[open an issue](https://github.com/jkwill87/mnamer/issues) before making major CLI or
configuration changes.
