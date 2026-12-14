# Changelog

All notable changes to this project are documented here.
The format is based on [Keep a Changelog](https://keepachangelog.com/).

## [Unreleased]

## [0.4.0] - 2026-12-13

A frozen listing can change or go away without hand edits. A forced
re-freeze finds every line range and sidecar line that points into the
old bytes and carries it to the new ones, and `remove` retires a listing
and its files once no chapter uses it. `verify` now checks callout
citations the way the build does, and `--version` tells the release apart
from every other build.

**What changes for an existing book.** One thing renders differently
without an edit: a chapter that ends on the closing fence of a listing
with callouts, with no newline after it, now closes that code block and
shows its badges, where it used to swallow them. `verify` now fails a
book with a `{{#callout}}` citation that names a label from a listing
its chapter does not show; `mdbook build` already refused that book. Two
changes reach scripts rather than pages: `freeze --force` writes nothing
while a line range or sidecar line into the listing would move, until
the script adds `--update-refs`, and `--version` prints the bare version
only for the release, so a script reading it from any other build sees a
commit or `(commit unknown)` after it.

### Added
- **`remove <tag>` retires a listing.** It drops the record from
  `listings.toml`, deletes the frozen file, and deletes any callout
  sidecar that names the tag, so a listing whose source is gone no longer
  needs a hand edit of the file the CLI owns. It refuses, changing
  nothing, while a chapter still reads one of those files (through
  `{{#include}}`, `{{#rustdoc_include}}`, or `{{#playground}}`, by any
  path) or names the listing in a `{{#diff}}`, and lists each use by
  chapter and line.
- **A forced re-freeze carries line ranges.** When `freeze --force`
  replaces a listing's bytes, it checks every chapter that includes a line
  range of it (`{{#include}}` or `{{#rustdoc_include}}`) or diffs one
  (`{{#diff}}`), and every sidecar `line` that counts in it, in the
  listing's own sidecar or on its side of a diff sidecar. If a range or
  line would now name different lines, it lists each one with its new
  numbers and writes nothing; `--update-refs` rewrites them and freezes. A range whose first or last line
  changed, or that gained a line just outside it, is carried and flagged
  for you to check, and one with no line left is flagged and left as it
  was. A script that re-freezes with `--force` stops where a range would
  move, until it adds `--update-refs`.

### Fixed
- **`verify` checks `{{#callout}}` citations.** A citation resolves only
  against the listings its own chapter shows, and the build fails on one
  that names a label from another chapter's listing (or from a listing
  the chapter no longer includes). `verify` passed such a book; it now
  reports each one with the build's message, at its chapter and line.
- **The bare `--version` now means the release.** It prints only for a
  crates.io install and for a clean checkout of the `v<version>` tag,
  `cargo install --git <repo> --tag v<version>` included (that one used to
  print the commit). Every other build names its commit, now marked
  `-dirty` when the sources had uncommitted edits or new untracked files.
  A tree with no `.git` (a ZIP download, a vendored git dependency), or a
  checkout git cannot read, prints `(commit unknown)`; both used to print
  the bare version. The release is still found when another tag sits on
  its commit, and the commit is picked up after `git gc` and in a
  reftable repository. A copy built inside some other repository (with no
  `.git` of its own, or one that is not a repository), or by cargo run
  from another repository's git hook, no longer reports that repository's
  commit. A build in a linked worktree no longer recompiles the crate
  every time. One case depends on cargo's cache:
  `cargo install --git <repo>` from a branch whose head is the release
  commit prints the commit, unless an earlier `--tag` install fetched the
  tag.
- **A chapter that ends on a listing with callouts keeps its closing
  fence.** When the chapter's last line was the closing fence, with no
  newline after it, the HTML build dropped the fence's last backtick, so
  the code block never closed and swallowed the badges after it.

### Security
- **serde_json 1.0.157** in `Cargo.lock`, for RUSTSEC-2026-0649
  (deserializing a `RawValue` from a `Map` skips validation),
  RUSTSEC-2026-0650 (stack overflow parsing a crafted `Value`), and
  RUSTSEC-2026-0659 (a non-UTF-8 error message from a `bool` map key). The
  only JSON mdbook-listings reads is the book mdbook passes it on stdin,
  built from the author's own sources, so no release was exposed; the bump
  clears all three advisories for `cargo install --locked`.

## [0.3.0] - 2026-11-02

Listings fit the page they are on, and the preprocessor reads a chapter
the way mdBook renders it. A listing can grow out of the text column,
wrap its long lines, sit inside a list item, or carry callouts on a diff
from a sidecar, and a `max-line-width` budget keeps frozen code inside
the width the book chose. Underneath, directives are found on the same
CommonMark parse mdBook renders with, so one in a code span, an HTML
comment, a blockquote, or a fence's info string is treated as the page
shows it, and one placed where its code block cannot render stops the
build with the line and the fix instead of breaking the page.

**What changes for an existing book.** Two things render differently
without an edit. With `show-listing-provenance` on, the provenance line
shows the path relative to the repository root (`schema/cqa.yaml`, not
`../schema/cqa.yaml`) and no path at all for a source outside it. Callout
badges on a Rust listing that mdbook wraps in a hidden `main` move down
two lines, onto the lines they annotate. Some books that built clean will
now fail: an include or diff inside a blockquote, an HTML block, or an
HTML comment, indented 4 or more under a line of text, sharing a fence
with another include, or written so that mdBook expands it but the
preprocessor does not (inside inline code, say) used to land on the page
in a shape it could not render, and now fails the build and `verify` with
the chapter, the line, and the fix. Everything else is opt-in: with
`wrap`, `width`, `max-line-width`, and `--source-url` unset, listings
render as before.

### Added
- **Listings inside list items.** A `{{#include listings/…}}` or
  `{{#diff}}` on its own line in a list item, or inside a fence in one,
  puts the item's indent on every line it inserts, so the listing renders
  as part of the item, with its number, caption, provenance line, and
  callout badges as anywhere else. The lines after the first used to land
  at column 0, which ended the item and left the rest of the code block
  as prose.
  Under a wide marker such as `10.` the directive was rejected as sharing
  its line with other text.
- **Wrapped listings.** `wrap="true"` on a `{{#include listings/…}}` or a
  `{{#diff}}` wraps its long lines in HTML instead of scrolling, and
  `listing-wrap = true` under `[preprocessor.listings]` makes that the
  book's default, which `wrap="false"` turns off for one listing. Each
  continuation row hangs 2 columns in, so a wrapped diff line stays
  attached to its `+`/`-` marker, and callout badges stay on the line they
  annotate. With `width="wide"` too, the listing widens first and wraps
  only what still doesn't fit. `verify` warns about a `wrap=` on a
  `snippets/` include, which has no effect.
- **Callouts on a diff without editing either file.** A
  `{{#diff <old> <new>}}` reads `listings/<old>..<new>.callouts.toml`, a
  sidecar of `[[callout]]` entries like a listing's, so a review of
  someone else's change can put its reasoning on the lines it is about.
  An entry lands on an added, removed, or context line: `line` counts in
  the new file, or in the old one with `side = "old"`. An entry on a line
  that no diff of the pair in the book shows fails the build, and
  `verify` checks that both operands name frozen listings. A listing's own
  sidecar still applies only to its includes.
- **Tags can contain `.`.** `freeze --tag parse-0.13.4` works, so a
  dependency's version no longer has to be spelled `0_13_4`. A tag still
  can't start or end with `.`, hold two in a row (that separates the
  operands of a diff sidecar's name), or end in `.callouts`.
- **A click pins a callout body open.** In HTML a callout's body used to
  show only while its badge was hovered or keyboard-focused. A click on the
  badge now keeps it open until the badge is clicked again, Escape is
  pressed, or the reader clicks outside the body, and pinning another
  closes it. A click or a drag inside the open body leaves it open, so its
  text can be selected. The badge reports its state with `aria-expanded`. Without
  JavaScript a body shows on hover and keyboard focus, as before.
- **Wide listings.** `width="wide"` on a `{{#include listings/…}}` or a
  `{{#diff}}` lets the listing grow out of the text column in HTML, and
  `listing-width = "wide"` under `[preprocessor.listings]` makes that the
  book's default, which `width="normal"` turns off for one listing. A wide
  listing grows evenly on both sides, only as far as its longest line needs
  and the page has room for, so one that fits stays as it was and one that
  still doesn't fit scrolls. It stops short of mdbook's prev/next chapter
  arrows, and a listing inside a blockquote, list or admonition stays in
  its box. Callout badges move with its right edge. The widening is done by
  `mdbook-listings.js`, so without JavaScript, and in the PDF, a wide
  listing renders as any other. `verify` warns about a `width=` on a
  `snippets/` include, which has no effect.
- **A line-width budget for listings.** `max-line-width = N` under
  `[preprocessor.listings]` sets the widest line a listing may render.
  `freeze` refuses a source with a line over it, naming each line and its
  width, and `verify` fails on any frozen listing over it, so a listing
  frozen before the budget was set is caught too. Lines are measured as the
  listing renders them: `CALLOUT:` marker lines are left out, and width is
  display columns (an em dash is one, a CJK character two, a tab advances to
  the next multiple of 8). For content the book can't reflow,
  `freeze --allow-long-lines` records `allow-long-lines = true` on the
  listing's record in `listings.toml`, which can also be added by hand. It
  is recorded only for a source with a line over the budget. Like `url`, it
  survives an unchanged re-freeze and is dropped when a forced re-freeze
  changes the content.
- **`freeze --source-url` links a listing's provenance path.** The URL is
  recorded as an optional `url` in `listings.toml`, and with
  `show-listing-provenance` on the line links the path to it. Meant for the
  file at the commit it was frozen from, so the link shows the same bytes
  as the listing. A source outside the book's repository, which otherwise
  shows no path, shows its file name linked. Re-freezing an unchanged source
  with `--source-url` sets or replaces the URL without touching the frozen
  copy, and the summary says `url updated`; a forced re-freeze of changed
  content drops it with a warning. Only `http://` and `https://` URLs are
  accepted, checked by `freeze` and again whenever `listings.toml` loads, so
  a hand-edited `url` that fails stops the build. A diff whose two operands
  show different paths now renders each in its own code span (`a` → `b`,
  not `a → b` in one).

### Changed
- **The provenance line shows a path a reader can follow.** It used to print
  the manifest's `source` verbatim, which is relative to the book root, so
  every listing in a book under `book/` read `../schema/cqa.yaml`, and a
  listing frozen from a sibling checkout printed a path into the author's
  machine. The line now shows the path relative to the repository root
  (`schema/cqa.yaml`), the nearest directory above the book that holds a
  `.git`, and shows no path at all for a source outside it, leaving the tag.
  A `{{#diff}}` with either operand outside the repo shows neither path. The
  hidden `data-listing-source` attribute on each anchor carries the same
  form, so a book built from a git checkout no longer publishes the sibling
  path even with provenance off. A book with no `.git` above it shows the
  path as before. `listings.toml` is
  unchanged and needs no re-freeze.
- **A cite of a callout that a diff shows unchanged says why it fails.** A
  `{{#diff}}` badges only added lines, so a marker on an unchanged context
  line renders no badge, and a `{{#callout}}` naming it has nothing to link
  to. The build used to fail with the generic "no callout marker defines"
  message, which reads like a typo in the label. It now says the marker sits
  only on a diff context line and to cite it from an `{{#include}}` of the
  listing. The authoring skill's directives reference now states the
  added-lines-only rule, which it never mentioned.

### Fixed
- **A `{{#diff}}` whose code block can't render where it sits fails the
  build.** One sharing its line with other text, inside a blockquote,
  inside an HTML block, or indented 4 or more under a line of text used to
  splice its block there anyway, leaving a fence mid-line, a diff that
  escaped its quote after the first line, literal backticks in the HTML, or
  a fence read as part of the paragraph. The build and `verify` now name
  the line and the fix, as they already did for an include sharing its
  line.
- **An include inside a blockquote or an HTML block, or indented 4 or more
  under a line of text, fails the build with the reason.** The first and
  last were reported as sharing their line with text; one inside an HTML
  block was spliced and showed as text. The indent counts from the list
  item's text when the directive is in one, so a listing at the item's
  indent is fine, and the `>` has to be on the directive's own line: one
  on the line after a quote, at the margin, renders after the quote.
- **A `{{#listing-ref}}` inside an HTML block fails the build and
  `verify`** instead of rendering as literal link text.
- **Two includes in one fence fail the build with the line** instead of
  crashing the preprocessor. A fence holds one listing; the second include
  is reported by the build and by `verify`.
- **An include indented inside its fence renders at the fence's indent.**
  The directive's own indent used to land on the listing's first line and
  nowhere else.
- **A directive in a fence's info string is left alone.** A `{{#diff}}`,
  `{{#callout}}` or `{{#listing-ref}}` written after the language on a
  fence's opening line (````` ````markdown {{#diff a b}} `````) was expanded
  when the line held an even number of backticks, as a four-backtick or
  tilde fence does, and a `{{#diff}}` there inserted its code block into
  the opener. Such a directive is now skipped, in a fence of any length or
  character, closed or not, and behind a blockquote or list indent. An
  `{{#include}}` there fails the build and `verify` as one that mdBook will
  expand, instead of as one sharing its line with other text.
- **A directive in an indented, unclosed, or nested code block is left
  alone.** An indented code block, an unclosed fence, and a fence behind a
  blockquote marker or indented four or more spaces in a list item all show
  their text as written, but a `{{#diff}}`, `{{#callout}}` or
  `{{#listing-ref}}` in one was expanded unless backticks quoted it. A
  `{{#diff}}` inserted its code block with no `> ` prefix or indent on its
  lines, which broke the page. A directive anywhere in such a block is now
  skipped, quoted or not, as one in any other fenced block already was. An
  `{{#include}}` there fails the build and `verify` as one that mdBook will
  expand; before, one in a blockquoted fence or indented four spaces failed
  as sharing its line with other text, and one in an unclosed fence was
  spliced into it.
- **Callout badges on a runnable Rust listing sit on their own lines.**
  mdbook wraps a Rust listing that has no `fn main` in two hidden lines of
  its own, and the badge placement counted them, so in HTML every badge in
  such a listing sat two lines above the line it annotates. The hidden
  lines are now skipped, whether the reader shows them or not.
- **`verify` checks a `{{#diff}}` whatever arguments follow its operands.**
  A `show-provenance=` on a diff made `verify` miscount its operands and
  skip it, so a diff naming a tag the manifest lacks passed `verify` and
  failed the build. It now reads diffs with the build's own parser. An
  include whose `lang=` value holds a `/` no longer reads as a missing
  listing either.
- **A sliced include badges only the sidecar callouts inside its slice.** An
  `{{#include listings/<tag>.<ext>:A:B}}` used to render every entry in
  `<tag>.callouts.toml`. An entry for a line before `A` landed on line `A`,
  and one after `B` got a badge past the end of the listing. The PDF listed
  their bodies under the listing too. Entries outside the slice are now
  left out, as an inline marker outside it already is, and so is an entry
  past the last line of a whole-file include. A `{{#callout}}` naming one
  now fails as an unknown label, unless the chapter shows that line in
  another include. A slice with an open start (`::B`) also put each sidecar
  badge two lines above its line; it now lands on it.
- **An include that mdbook expands behind the preprocessor's back now fails
  the build and `verify`.** The preprocessor leaves a `{{#include listings/…}}`
  or `{{#include snippets/…}}` alone when it sits in inline code, is written
  with a space after `{{` or a tab after `#include`, or is escaped with a
  backslash whose closing `}}` is on a later line. mdBook's own `links`
  preprocessor runs afterwards and expands it anyway, in inline code and in
  HTML comments alike. When the file existed, its contents landed in the
  middle of the prose; when it didn't, mdBook logged an error and still
  exited 0, and `verify` passed. Both now report the chapter and line, say
  that mdBook will expand the include, and suggest the `\{{#include …}}`
  escape, written on one line. Includes that the preprocessor sees and
  deliberately hands to mdBook (an anchor-name suffix such as
  `snippets/foo.rs:setup`) are unaffected, and so is text inside a frozen
  listing.
- **`verify` fails on an include that shares its line with other text.** The
  build has always rejected a `{{#include listings/…}}` or
  `{{#include snippets/…}}` outside a fence with prose on the same line, since
  the code block it expands to has to start a line, but `verify` passed it. So
  a book that passed the pre-commit gate could still fail in CI. Both now run
  the same check, and after the file and line both print the same message,
  which names the include's path (for a snippet the build used to print a
  `listings/` path that did not exist).
- **A listing commented out with `<!-- … -->` fails the build and `verify`
  instead of keeping its number.** The preprocessor spliced an include inside
  an HTML comment as usual, so the listing took a number and a List of
  Listings entry that the page never showed, and the next visible listing was
  numbered as if it were there. Directives inside a comment are now skipped.
  For an include that is an error, because mdBook's `links` preprocessor would
  still expand it there: the message names the chapter and line and suggests
  the `\{{#include …}}` escape, which keeps the include in the comment. A
  `{{#diff}}`, `{{#callout}}`, `{{#listing-ref}}` or `{{#list-of-listings}}`
  inside a comment is left as written, hidden with the comment.
- **A fence line inside an HTML comment no longer swallows the code block
  after it.** Fenced blocks were found by pairing fence lines, so a
  ```` ``` ```` left inside `<!-- … -->` (or a raw HTML block) opened a block
  that ran on through the next real one: that listing lost its language,
  its callout markers were not rendered, and directives in it were judged
  against the wrong block. Fenced blocks are now read with the same
  CommonMark parse mdBook renders with, so they match the code blocks on the
  page.
- **A listing or paragraph written right after an include renders.** The
  anchor `<div>` the preprocessor leaves after each listing opens an HTML
  block, which runs to the next blank line. With none after it, a second
  include on the next line, or prose directly below a listing, landed inside
  that block and showed as raw text. A blank line now follows every anchor.
- **Inline code is recognised the way the page renders it.** Whether a
  directive in prose is a quoted example used to be decided by counting
  backticks before it on its line, which misread four cases. A directive
  inside a double-backtick span (``` ``{{#diff a b}}`` ```) was rendered, and
  so was one inside a code span that starts on the line before. One after a
  double-backtick span holding a literal backtick was left as text, and so
  was one after a backslash-escaped backtick. Prose is now read with the
  same CommonMark parse that finds HTML comments and fenced blocks, so all
  four follow the code spans the page shows. Inside a fenced block or raw
  HTML block, where CommonMark reads no inline code, a directive after an
  odd number of backticks on its line is still treated as a quoted example.

### Security
- **pulldown-cmark 0.13.6** in `Cargo.lock`, for RUSTSEC-2026-0414
  (exponential event growth with `ENABLE_WIKILINKS`) and RUSTSEC-2026-0433
  (quadratic parsing of nested image wikilinks, under the same option).
  mdbook-listings never sets that option, so no release was exposed; the
  bump clears both advisories for `cargo install --locked`.

## [0.2.2] - 2026-09-27

A documentation release. The preprocessor and the CLI behave exactly as
they did in 0.2.1; what changes is how the authoring skill is installed,
and the README that crates.io shows now says so instead of pointing at
the retired plugin channel.

### Removed
- **The Claude Code plugin manifests.** The authoring skill has one install
  channel now, the Agent Skills CLI: `npx skills add padamson/mdbook-listings`.
  The plugin channel carried nothing the skill directory does not, and the
  installs it produced went stale against main. If you enabled the plugin,
  run `/plugin uninstall mdbook-listings@mdbook-listings` and install with the
  command in the README.

## [0.2.1] - 2026-09-07

Listings can say what they are and where they came from, and `verify`
grew three warnings for slips that used to build clean.

**What changes for an existing book.** Unlike 0.1.1 and 0.2.0, this
release is not byte-identical for every book. A caption containing
backticks now renders them as code rather than as literal backticks —
almost certainly what its author intended, but it is a visible change to
a page you already published. Everything else is opt-in: with
`show-listing-provenance` unset, listings render exactly as before, and
the new `verify` findings are warnings that leave the exit code alone.

### Fixed
- **A caption's inline markdown now renders in HTML.** ``caption="Adding
  `toml_edit` as a dependency"`` reached the reader with literal backticks,
  because the caption is emitted inside a raw HTML block that CommonMark
  never looks into. The List of Listings (which is emitted as markdown) and
  the PDF backend already rendered it, so the surfaces disagreed; the
  sidebar's `"append"` rung, which builds its label from a JSON manifest,
  disagreed with both. Backticks, emphasis and links now render the same way
  in all four. A caption that happens to open with a block marker (`1.`,
  `- `, `# `, `> `) stays literal text rather than becoming a list or heading
  inside the caption, and raw HTML is neutralised to visible text, the same
  rule callout bodies already follow.

### Added
- **`verify` warns on an argument a snippet cannot render.** A `snippets/`
  include emits no locator anchor, and the caption, the label it registers
  and the provenance line all render off that anchor — so `caption=`,
  `label=` and `show-provenance=` were parsed, accepted and silently
  dropped, which on the page is indistinguishable from an argument the
  author forgot to write. Each is now reported with the chapter, line and
  path. A label is the worst of the three: nothing renders it, and a
  `{{#listing-ref}}` pointed at it fails the build from a different file.
  `lang=` is unaffected — it sets the emitted fence's info string, which
  snippets do get. Warnings, so the exit code is unchanged.
- **Listings can show where they came from.** With
  `[preprocessor.listings] show-listing-provenance`, each listing renders a
  muted line beneath its caption naming the `source` path the manifest
  recorded, followed by its tag as a pill —
  `../src/install.rs` `(install-v4)`. The path
  leads because that is what comparable toolchains show and what a reader
  recognises: the Rust Book labels it `Filename:`, Docusaurus and Material
  for MkDocs give it the code block's title bar. Nothing has a precedent for
  showing a snapshot revision beside a listing, so the tag trails as
  metadata about the path rather than as a second path.
  Until now nothing on the page said which file a listing was, so books
  that freeze one file once per authoring step had to spend the caption on
  identity; the reader met seven listings of the same file distinguished
  only by whatever the author remembered to write. The tag is what the
  tool derives and the manifest keys on, so it names the artifact *and*
  its iteration; the path is the file a reader can open, which is why it
  comes from `source` rather than from the frozen copy under
  `src/listings/`. A `{{#diff}}` names both operands, collapsing the path
  to one when its two tags were frozen from the same file. The
  List-of-Listings index stays caption-only. Off by default; a
  `show-provenance="true|false"` argument on `{{#include}}` or `{{#diff}}`
  overrides the book setting in either direction.
- **`verify` warns on a callout marker no prose picks up.** A `CALLOUT:`
  marker whose badge renders in some chapter, but that no `{{#callout}}`
  directive anywhere references, is reported as a warning naming the
  frozen file and line. The reverse direction (a reference to a missing
  marker) already failed the build; this covers the quieter slip, where
  the marker is added while editing the source and the prose never gets
  written. Only rendered markers are reported — a marker in a frozen
  version no chapter shows, on a line outside every include's slice, or
  on a context line of a diff produces no badge and stays silent. The
  exit code is unchanged: annotation without prose still builds.
- **`verify` warns when a slice ends on a callout marker.** A sliced
  `{{#include}}` whose end line is a `CALLOUT:` marker renders the badge
  while excluding the line it annotates, so the badge attaches to
  nothing. Slice bounds are line numbers and shift every refreeze, which
  makes this easy to hit without noticing. The warning names the chapter
  and line of the directive, the range, the label, and the annotated
  line the slice excludes. A marker on the file's last line is exempt
  (its badge clamps to the last visible line in every rendering), and
  `snippets/` includes are covered as well as `listings/` ones.

## [0.2.0] - 2026-08-04

One authoring idiom for both directives, plus the dual license and a
library surface cut back to what the binary and its tests actually use.
Nothing here changes what an existing book renders: the fenced
`{{#include}}` form is byte-identical to before, so books upgrade without
edits. The major bump is for the Rust API, which no published crate
depends on.

### Added
- **`{{#include}}` no longer needs a surrounding fence.** A directive on
  a line of its own renders the whole code block, matching how
  `{{#diff}}` has always worked. The highlight language comes from the
  file extension (`.rs` opens a `rust` fence, `.yml` a `yaml` one), and
  an extension the mapping doesn't name is used as written.
- **`lang="..."` on `{{#include}}`** overrides the language the file
  extension implies, for listings whose extension doesn't name their
  highlighter.

### Changed
- An `{{#include}}` still wrapped in a fence behaves exactly as before,
  and both forms produce byte-identical output, so existing books need
  no edits.
- The error for an unfenced include is replaced by a narrower one. It
  now fires only when the directive shares its line with other text,
  where no code block can be rendered at all.

- **Dual licensed as `MIT OR Apache-2.0`** (was MIT). Apache-2.0 adds a
  patent grant; keeping MIT alongside it means nothing that relied on the
  0.1.x terms loses them. `LICENSE` is now `LICENSE-MIT`, beside a new
  `LICENSE-APACHE`.

### Fixed
- **`{{#diff}}` no longer breaks out of its own code block** when the
  listings being compared contain a fence of their own. Both directives
  now size the fence they emit to the content it wraps.

### Removed
- **The Rust library surface is no longer public.** `lib.rs` exposed
  fourteen modules that nothing outside the crate consumed: crates.io
  reports zero reverse dependencies, and in-repo only `tests/install.rs`
  builds against the library. All but `install` are now crate-private,
  and the CLI moved from `src/main.rs` into `cli::run` so it no longer
  needs them public either. This is the breaking change behind the major
  bump, and it exists so that future features stop forcing one:
  adding an error variant or a directive field is no longer a semver
  event. `InstallOutcome`, the last publicly-reachable enum, is now
  `#[non_exhaustive]` for the same reason.

## [0.1.1] - 2026-08-01

Non-breaking follow-up: opt-in listing numbers, optional captions, and
listing-scoped callout badges. Existing books are unchanged unless they
opt in; with numbering off and no captions the preprocessor output is
byte-identical to 0.1.0.

### Added
- **Automatic listing numbers.** Each listing renders a `Listing N.M`
  label — `N` the chapter's section number, `M` the listing's order of
  appearance across `{{#include}}` and `{{#diff}}`. Opt-in via
  `[preprocessor.listings] number-listings` (default off).
- **Listing captions.** `{{#include}}` and `{{#diff}}` accept an optional
  `caption="..."`, rendered with the number as `Listing N.M — caption`.
- **Listing-scoped callout badges.** Badges read as `5.3.1` (listing
  number plus within-listing ordinal) rather than a bare `1`, in the
  listing and in prose `{{#callout}}` cross-references.
- **`{{#diff}}` context window.** An optional `context=N` argument sets the
  unified-diff context radius (default 3, matching `diff -U3`), so a hunk
  can show enough surrounding lines to place a change. A malformed value
  falls back to the default rather than dropping the directive.
- **List of Listings index.** A `{{#list-of-listings}}` marker renders a
  book-wide index of every numbered listing, grouped by the chapter it
  appears in and linking to each one. Opt-in via
  `[preprocessor.listings] list-of-listings` (default off). Each numbered
  listing's caption gains an `id` so the index (and other prose) can link
  to it.
- **List of Listings sidebar.** With
  `[preprocessor.listings] list-of-listings-sidebar`, the bundled JS renders
  a sidebar view of the numbered listings. `"append"` adds a self-contained
  "Listings" section below mdbook's table of contents listing every listing
  book-wide, placed inside the sidebar scrollbox after the navigation tree so
  it flows below the tree and scrolls with it. `"nested"` places each of the current
  page's listings in mdbook's per-page header tree, under the heading it
  lives beneath, so a listing appears only when you are on its page and its
  section is expanded, and folds with that heading. `"off"` (default) emits
  nothing. Each entry links to a listing's anchor. HTML output only.

- **Stable listing cross-references.** `label="..."` on `{{#include}}` and
  `{{#diff}}` names a listing; `{{#listing-ref <label>}}` in prose renders
  the listing's current `Listing N.M`, hyperlinked (plain text in the
  typst-pdf renderer), so a reference can't go stale when numbers shift.
  Unknown and duplicated labels fail the build with the chapter and line,
  like an unknown `{{#callout}}`. `verify` accepts the new argument.
- **Appendix letter listing numbers.** Listings in a suffix chapter titled
  `Appendix A …` number as `Listing A.1`, `A.2` (badges `A.1.1`, index
  entries and `{{#listing-ref}}` targets included). mdbook has no appendix
  concept — suffix chapters arrive unnumbered — so the letter is derived
  from the chapter's own title; a real mdbook section number always wins,
  and non-appendix suffix chapters (Introduction, a List of Listings page)
  stay unnumbered.
- **`--version` identifies non-release builds.** A binary built from git
  reports `<version> (<short sha>)` unless HEAD sits exactly on the
  release tag, so a build from `main` is distinguishable from the release
  and "rebuild to pick up the fix" is verifiable. Installs without git
  (crates.io, source tarball) print the bare version as before.

### Changed
- Callout badges render as pills at any width, so a bare `1` and a scoped
  `5.3.1` share one shape in prose and in listings.

### Fixed
- **Callout badges survive soft-wrap.** Badge placement now measures each
  target line's rendered box instead of assuming one visual row per logical
  line, so a book can enable `white-space: pre-wrap` on listings (long
  lines wrap instead of forcing horizontal scroll) without badges below a
  wrapped line drifting onto the wrong line. The average-row-height scheme
  remains as the no-JS fallback.
- **Callout badges place correctly in Safari.** Badge placement measured
  a Range over the line's leading whitespace; release Safari returns a
  two-line union rect for a Range on the whitespace character at a line
  boundary in `white-space: pre` content (its top is the previous line's
  top), so every badge sat one line high — uniformly, since code lines
  almost all start with indentation. Placement now measures the line's
  first non-whitespace glyph, which every engine boxes identically.
- **Callout badges place correctly before the code font loads.** Badge
  positions were measured once at `DOMContentLoaded`; on a cold cache the
  async code font then swapped in, reflowed the listing, and left every
  badge several lines low until a resize or reload. Placement now re-runs
  when the font set finishes loading (`document.fonts` ready and
  `loadingdone`) and on window `load`, so first paint on a cold cache ends
  up correct without user intervention.

## [0.1.0] - 2026-06-13

First release. Managed code listings for mdbook, built around four
primitives and a verification gate (each is a user-story chapter in the
[book](https://padamson.github.io/mdbook-listings/)).

### Added
- **`install`** — one-shot setup of an existing book: registers the
  preprocessor, refreshes the bundled CSS/JS on every build, and seeds
  `.gitignore`. Idempotent.
- **`freeze`** — snapshot a source file under a tag and embed it via
  mdbook's `{{#include}}`. Derives a default tag, prints the
  ready-to-paste `{{#include}}`/`{{#diff}}` directives, and a `list`
  subcommand catalogues the manifest.
- **`{{#diff a b}}`** — render a unified diff between two frozen tags
  inline, with a `live:` operand for diffing against current source and
  `START:END` line-range support.
- **Inline callouts** — `// CALLOUT: <label>` markers (and sidecar TOML
  for code you don't own) produce numbered badges with hover bodies and
  `{{#callout}}` prose cross-references; inline-markdown bodies; badges on
  a diff's added/changed lines only.
- **`verify`** — fails the build when a frozen snapshot no longer matches
  its recorded hash, a listing reference doesn't resolve, or a sidecar is
  dangling; warns on orphan files and on `live:` operands that trade away
  freeze stability.
- Claude Code plugin (marketplace + bundled skill) giving an agent a
  current reference for the CLI and directive syntax while authoring.

[0.4.0]: https://github.com/padamson/mdbook-listings/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/padamson/mdbook-listings/compare/v0.2.2...v0.3.0
[0.2.2]: https://github.com/padamson/mdbook-listings/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/padamson/mdbook-listings/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/padamson/mdbook-listings/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/padamson/mdbook-listings/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/padamson/mdbook-listings/releases/tag/v0.1.0
