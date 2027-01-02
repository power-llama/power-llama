# Changelog

Versions follow [Semantic Versioning](https://semver.org).

## [Unreleased]

- The picture of a slide no longer shakes while the song plays, in the themes of the modern view that have one.
- The title, the artist and the album scroll in the modern view, large or small, when they are too long, instead of being
  cut.

## [1.0.0-beta2] - 2027-01-02

- Every button and slide of the main window, the equalizer and the playlist says what it does in the place of the title
  when the mouse is on it, as the letters on the left did. The title comes back after a click.
- The plugin `Llamas of the splash screen` shows another llama at each start, at random with that of the program. From
  December 18 to 31, that of Christmas is always there.
- The window about the program shows its logo.
- The buttons of the windows are larger, with the same room above and below their text.
- The page `Global shortcuts` of the preferences always shows the keys, in gray as long as they are off, and says more
  clearly what its box does.
- Plugins can be written in Go without a detour: the player calls the function that prepares their code, `_initialize`.
- The title in the taskbar, when it scrolls or bounces, is that of the main window, without the name of the program.
- The movement of the title in the taskbar is in gray in the preferences when the player is only in the notification area.
- The windows, the columns of the preferences and the menu become wider when their texts are long: none is cut, whatever the
  language. In French, a button of the skin browser was.
- Pause fades the sound out in a quarter of a second, as stop does, instead of cutting it.
- `Attached windows` is now called `Keep windows together`. Beside it, the page `Display` of the preferences chooses how:
  `Stacked`, one under the other as before, or `As they are`, where you put them, such as the playlist on the side. Then
  dragging any of them moves them all. On Wayland, they can only be stacked.
- A modern view, in the menu and in the page `Display` of the preferences: a single window that can be resized, larger and
  easier to read than the classic ones, with the playlist, a search as one types, and the equalizer. Its texts are in
  Figtree and its titles in Bricolage Grotesque, unless its theme brings others. Each view keeps its place on the
  screen. The skins only change the classic ones.
- The modern view shows the cover of what plays: that of the file, or `cover`, `folder`, `front`, `album` or `albumart` in
  its folder (`.jpg`, `.jpeg` or `.png`). Llamelody, the mascot, takes its place when there is none.
- The modern view has a small player: the cover, the title, the position, and the buttons for the song before, pause and the
  next song. A button, a double click on it, `Ctrl+W` or the menu go from one to the other. It is moved from
  anywhere, its wheel changes the volume, and it keeps its own place on the screen.
- The modern view has themes, from a single picture to a file that sets everything: backgrounds, pictures, fonts, buttons, lines,
  slides, each bar of the spectrum. `New theme...` makes one from two colors or a picture, and shows it at once. `Copy this
  theme` writes every setting in a file, whose changes are seen as soon as it is saved, and whose mistakes are told with
  their line. `Export...` makes a `.poncho` file to share: the program opens them, and they have their own icon.
- The program shows the classic windows and the modern view side by side, and asks which one to start with, until one is
  chosen. `Classic view` and `Modern view`, in the menu, or `View`, on the page `Display` of the preferences, change it later.
- The large player has less empty room: in a window of 840 x 560, the playlist shows 11 files instead of 6. The corners of the
  window are slightly less round.
- The large player can be made smaller, down to 640 x 420, and starts at 840 x 560. Its edges are easier to catch, above all its
  corners, and a right click opens the menu anywhere on it, except on a file or on the visualizer.
- In the modern view, the options that only concern the classic one are gray in the preferences.
- The preferences, and the windows that ask something, stay above those of the player, also when it is always on top. It is
  not while the preferences are open.

## [1.0.0-beta1] - 2026-12-31

- SID files, the music of the Commodore 64, play with a new plugin. Each song of a file has its own line in the playlist,
  and the one that the file names plays first. The file info shows the copyright.
- These songs never end by themselves. They play for the time that the list of the High Voltage SID Collection gives when
  the files are in it, or for three minutes. The page `Song durations` of the preferences changes this time, and chooses
  another list.
- Opening a file that is no longer there leaves the playlist as it was: it was emptied, also for the next launch.
- A wrong value in `config.toml` no longer loses the other settings, and the file is kept as `config.bak`.
- A crash while the playlist is saved no longer leaves half of it.
- A damaged file no longer stops the sound, nor the reading of titles, until the next launch.
- A radio that changes its rate, or goes from stereo to mono, no longer plays at the wrong speed from then on.
- A song of a plugin that ends before its announced time lets the next one play.
- The left and the right are no longer swapped after a slow seek, and a seek at the very end of a song no longer blocks
  the player.
- A server that sends less than it says is asked a few times again, and no longer without end.
- Files are read two seconds in advance: a network drive or a slow disk that stops for a moment is no longer heard, and a
  longer stop gives silence instead of losing the sound output.
- Pause and stop answer at once while a file opens, also with a slow plugin.
- Skins and plugins can no longer use up the memory or the processor: their pictures, shapes, animations and code have
  limits. In a skin that is a folder, a file that cannot be read no longer refuses the others.
- Playlist files no longer lose the songs whose names start with `#` or a space, those that come after a missing number in
  a PLS, nor those written as `file://` addresses. Large PLS files open at once.
- A link to a folder inside itself no longer adds its songs several times.
- Large folders are listed, and opened plugins prepared, without freezing the windows.
- The size and the effect of the visualization window are also kept when the player quits with it open.
- A folder of a radio plugin plays at once, even if the player is minimized just after.
- Windows with a field for a text no longer use the processor all the time.
- A plugin or a skin of a link has an hour to arrive on a slow connection, and no longer 30 seconds.
- "Stop after current" is no longer forgotten when a plugin is offered, a right click no longer blocks the position slide
  that is held, and the rate of high resolution files (192 kHz) stays in its place.
- The media controls of Windows no longer show the artist and the album of the file before with a radio or a file without
  tags.
- With shuffle, choosing a song no longer skips those that were still to come: they play after it.
- Betas and release candidates come before important versions. Only a player that is in one installs the next ones, up to
  the final version, or a player that asks for them in the preferences, on the page `General`.

## [0.9.3] - 2026-12-31

- Effects applied to the sound come as plugins. The first one has a reverb and a compressor. The page `Effects` of the
  preferences chooses those that are applied, their order and their settings, while the music plays. An effect that
  fails, or for which the computer is too slow, is turned off, and the player says so.
- Websites can have a button that installs a skin or a plugin: the README says how to write its `power-llama://` link.
  What does not come from Power Llama is only downloaded after a question, which shows where it comes from.
- macOS: audio files, playlists, skins and plugins open from the Finder.

## [0.9.2] - 2026-12-31

- The splash screen also updates the translation in use, without a new version of the program. The preferences
  turn this off, apart from the updates of the program, and have a button to look for a new translation.
- The program only contains English: French is downloaded like the other languages, by itself, at the first
  launch of this version. Without a network, the texts are in English until the next launch with one.
- Plugins: what few people need leaves the program, and comes on demand.
- The preferences have a page for the plugins: it lists them, says what each one plays or has, and installs, turns off or
  removes them, without a restart.
- The splash screen updates the plugins that are installed. The preferences turn this off, apart from the updates of the
  program and of the translations, and have a button to look for updates.
- Opening a plugin, a `.llama` file, installs it: from the file manager, by dropping it on the window, or on the command
  line.
- The effects of the visualization window are the first plugin. Without it, nothing shows this window. The
  visualizers of the skins do not change.
- Modules (MOD, S3M, XM, IT), MIDI and Speex are plugins too. When a file needs one, a window offers to download it, and the
  file plays at once: one question for a whole playlist. The page of the MIDI sound bank comes with its plugin.
- The search for radios is a plugin too. Without it, neither the menu nor `Ctrl+R` shows it; addresses, playlists and
  bookmarks still play radios. The page of the plugins says to which servers each one connects.
- Plugins can also list folders on the Internet, at any depth, and add one with all those below. None does yet.
- The file dialogs, and the files that the system opens with the program, follow the plugins that are installed.
- Plugins have an icon of their own in file managers: Llamelody, the mascot of Power Llama.
- A file played from an Internet address always ends, and the next entry plays. Some of them repeated their
  last moment for ever.

## [0.9.1] - 2026-12-31

- The project moved to [power-llama/power-llama](https://github.com/power-llama/power-llama), where the
  updates now come from. Versions up to 0.9.0 announce the new one but cannot install it: download it once
  from the page of the release.
- German, Spanish, Japanese and simplified Chinese: the splash screen downloads the language of the system from
  GitHub, and the preferences list all of them. They were not yet read by people who speak them.
- The display shows the characters that the font of the skin lacks, such as Japanese, Chinese or Cyrillic, with
  a font of the system. They were blank.

## [0.9.0] - 2026-12-31

- The updates no longer need a token: the repository is public. `POWER_LLAMA_GITHUB_TOKEN` is ignored.
- An AppImage for Linux on ARM (aarch64), which updates itself like the other one.
- Windows: the program is built, tested and published as a single `.exe`, with its icon, which updates
  itself. It is not signed: the README says how to accept it the first time.
- macOS: an application for Macs with an ARM or an Intel processor, which updates itself as a whole. It is
  not signed by a developer known to Apple: the README says how to accept it the first time.
- macOS: a player that is only in the menu bar no longer leaves its picture in the Dock while it is hidden.

## [0.8.0] - 2026-12-31

- A single player at a time: files opened from elsewhere go to the one that is already open.
- Options of the command line drive it: `--play`, `--pause`, `--play-pause`, `--stop`, `--next`,
  `--previous`, and `--add` to add files to the playlist.
- The media keys and the controls of the desktop drive the player, and show what plays: MPRIS on Linux, and
  those of Windows and macOS.
- A double click on a skin (`.wsz`) in the file manager loads it. Windows is told about the audio files,
  playlists and skins that the program opens too.
- Bookmarks for files and addresses: `Alt+I` adds what plays, or the selected lines of the playlist. They are
  in the menu, and `Ctrl+Alt+I` opens a window to name, order and remove them.
- The llama has something to say on the splash screen, when there is no update.
- A new description, in the window about Power Llama and in the applications menu on Linux.
- Languages can be added without building the program: `Add a language...`, in the preferences, opens their folder.
- The names of the equalizer presets are translated.
- An icon in the notification area, with a menu: a click shows or hides the player, the middle button pauses,
  the wheel changes the volume. `Taskbar`, in the preferences, chooses between the taskbar, the notification area
  and both.
- `Ctrl+P` opens the preferences, with a tree of pages. The language, crossfade, ReplayGain, MIDI sound bank,
  title in the taskbar and automatic updates are now there, and no longer in the menu, which was too long.
- Global shortcuts, to turn on in the preferences: keys that drive the player from any program. On Wayland, the
  desktop chooses the keys, through its portal.

## [0.7.4] - 2026-12-31

- `Ctrl+R`, or Radios in the menu, finds Internet radios by name, genre and country in a directory, Radio
  Browser, and shows the most popular ones first. `Enter` plays one, `Ctrl+Enter` adds it to the playlist.
  Only this window asks the directory, which is told which radio plays from there.

## [0.7.3] - 2026-12-31

- Visualizations in a window or in full screen: `Ctrl+Shift+K`, or Visualization in the menu. Eight effects
  follow the bass, the trebles and the beats, and fade into one another by themselves or with `Space`.
- The other windows (about, file info, searches, skin browser...) have a thin border of our own, the same
  all around, under a title bar with three lines. Their colors are those of the skin. The main window, the
  equalizer and the playlist do not change.

## [0.7.2] - 2026-12-30

- The menu opens in front of the player with "always on top" too (Linux, X11).

## [0.7.1] - 2026-12-30

- The menu no longer opens behind the player when another menu was already open.

## [0.7.0] - 2026-12-30

- Internet radios and files play from their address, `http` or `https`: MP3, AAC, and Ogg with Vorbis or
  Opus. `Ctrl+L` asks for one to play, also in the menu, and ADD > URL, or `Ctrl+L` in the playlist, for
  one to add. The command line and playlist files take them too.
- The title tells how much is ready while the sound waits for the network. When the connection stops, it
  comes back by itself: a radio goes on, and so does a file from where it was. One cannot seek in them.
- The title and the playlist show what a radio plays now, before its name.
- An address may lead to a playlist (`.pls` or `.m3u`), as most radios give: when it plays, what is in
  this playlist takes its place.

## [0.6.0] - 2026-12-30

- Presets of the equalizer can be saved under a name. They are in the PRESETS menu, and `My presets...`
  there saves, replaces, loads and removes them.
- A preset file (`.eqf`) that has several presets, or a library (`.q1`), adds them all to this menu.
- Flat presets from files are exactly flat.
- AUTO works: a file that has its own preset plays with it. PRESETS saves one for the current file, and a
  default one for the others; without it, they play with the gains you had.
- The equalizer gives what its sliders show. Bands added up before: all at +12 dB, some frequencies
  got +21 dB. Presets sound milder than they did.
- PRESETS can change the bands to the ISO frequencies, one for each octave from 31.5 Hz to 16 kHz. The
  labels are part of the skin and stay the same: the display has the right ones.
- A click on the +12, 0 and -12 dB labels of the equalizer sets all the bands.
- Options of the visualizer, with a right click on it: thin bars, fire and single color styles, peaks or
  not, speeds of the fall, and an oscilloscope made of dots, lines or solid.
- The windowshade mode has its own choice of visualizer, with a VU meter for the left and right channels.

## [0.5.0] - 2026-12-30

- `J` finds a file of the playlist as you type: a few words, in any order, without accents. `Enter` plays
  it.
- Queue: `Ctrl+Enter` in this window, or `Q` in the playlist, chooses what plays next, before the rest.
  A number after the title gives the place in the queue.
- `Ctrl+Z` in the playlist, also in the MISC > SORT menu, takes back the last changes: files that were
  removed, added or sorted, and a list that another one replaced.
- The mouse moves the selected lines of the playlist, and so do `Alt+Up` and `Alt+Down`.
- `Ctrl+E` changes the path of an entry of the playlist. It is also in the MISC > OPTS menu, which now has
  the options of the playlist and leads to the main menu.
- REM > MISC opens a menu, which removes duplicates or missing files.
- The MISC > OPTS menu sets the size of the font of the playlist, from 8 to 24.
- A playlist at least 350 pixels wide shows a small visualizer while the main window is hidden or in
  windowshade mode. A click changes its mode, as in the main window.
- The file info (`Alt+3`) changes the tags: artist, title, album, date, genre, track and comment, in all
  formats but modules and MIDI. From the playlist, it is about the selected file.
- MISC > OPTS saves the playlist as a web page, which opens in the browser.
- Long playlists on a slow disk or a network: the titles of the lines on the screen are read first, and
  those that were read are kept at the next launch.
- Files dropped on the playlist go where the pointer is, and no longer to the end (not on Wayland).

## [0.4.1] - 2026-12-30

- Always on top also applies to the main window after a launch (X11): only the equalizer and the
  playlist stayed above the other windows.

## [0.4.0] - 2026-12-30

- Gapless playback: the next file is opened before the end of the current one, and the silence that
  encoders add is removed (MP3, AAC in MP4 files, Ogg Vorbis).
- Crossfade between files, from 2 to 12 seconds, chosen in the menu. The files of an album still follow
  each other without a gap, unless the menu says otherwise.
- Plays Opus (`.opus`, `.ogg`) and Speex (`.spx`) files.
- Plays modules (`.mod`, `.s3m`, `.xm`, `.it`). The file info shows the names of their samples and
  instruments, where authors often leave messages.
- Plays MIDI files (`.mid`, `.midi`, `.kar`, `.rmi`), with the sound bank of the system, or a `.sf2`
  file chosen in the menu.
- The menu chooses the sound output. When it is unplugged, the music goes on in the default one, and
  comes back once it is plugged again.
- ReplayGain, from the tags of the files (also those of Opus): the menu chooses the same level for all
  files or all albums, a preamp, and whether to prevent clipping. Off by default.
- `Shift+V` fades out in 3 seconds, then stops. `Ctrl+V` stops after the current track. `Ctrl+Z` and
  `Ctrl+B` go to the start and the end of the playlist. All are also in the menu, under "Playback".
- `Ctrl+J`, also in the menu, asks for a time in the current track, like `1:30` or `90`.
- Messages longer than the place of the title stay until their end was shown.
- With shuffle and repeat, the last file of a round is no longer the first one of the next.

## [0.3.0] - 2026-12-30

- The equalizer and the playlist have their own windows, which stay where they are put, also at the
  next launch. The taskbar only has the main one. The menu attaches the three in a single window, as
  before. This is the default on Wayland, where a program cannot place its windows.
- Windows snap to each other and to the edges of the screens, from 10 pixels (not on Wayland).
- The main window takes along the windows that touch it, directly or through another one. They still
  touch in double size and windowshade mode. Moving another window undocks it.
- `Alt+W` and the menu hide the main window, and bring it back. It comes back by itself when the
  equalizer and the playlist are both closed, and stays in the taskbar.
- In windowshade mode, the arrow on the right of the playlist changes its width. A click on the corner
  of the playlist no longer changes its size.
- The title tells what the letter under the mouse does, on the left of the main window. With the button
  down, the mouse slides from one to another. They act when it is released, also the one of the menu.
- A window whose title bar is out of the screens comes back, at launch and when a screen goes or
  changes, with those docked to it (not on Wayland).
- Texts name Winamp only for the skins that can be loaded, and say that Power Llama is an independent
  project.

## [0.2.0] - 2026-12-30

- The mouse cursors of skins, animated ones too.
- Clicks go through the parts of the window that skins cut.
- The playlist uses the font that the skin asks for, or else one with the widths of Arial.
- The windows about the file and the program have the frame of the skin (`gen.bmp`, `genex.bmp`), and
  the menu has its colors.
- A skin browser (`Alt+S`), which applies skins as the selection moves, and removes them. A random
  skin, once or for each file.
- Reads more old skins: archives made by the first versions of PKZIP, damaged or unusual bitmaps.
  What small bitmaps do not cover is black, no longer transparent.
- Compared with screenshots from the time: place and background of the sliders of the
  equalizer, shape of its graph, and blank before the time with `nums_ex.bmp`.

## [0.1.3] - 2026-12-30

- A splash screen for two seconds at startup, with the logo and the version.
- Automatic updates happen on the splash screen, which shows their progress, then restarts Power Llama
  in its new version with the same files.
- The picture of the splash screen in the window about Power Llama.
- The title of the window is short and scrolls, for the taskbar. The menu chooses between no
  scrolling (the whole title, as before), scrolling, and bouncing.

## [0.1.2] - 2026-12-30

- Linux: the AppImage adds itself to the applications menu, with its icon, and to the programs that
  open audio files and playlists.

Compared with 22 classic skins:

- The time of the playlist and of the windowshade mode no longer hides the colon of the skin.
- The buttons of the title bar are only drawn when pressed.
- The graph of the equalizer: shape of its curve, preamp line, and no graph in skins without one.
- Tiles of the title bar of the playlist, light beside the play sign, dot of the bitmap font, last
  character of the title, and blanks.
- The colors of skins whose text files are in UTF-16.

## [0.1.1] - 2026-12-30

- Linux: play through the sound server (PipeWire or PulseAudio), so through the output chosen in the
  desktop, instead of taking the first sound card.
- Linux: a smaller sound buffer, so that pause, seek, volume and equalizer are heard sooner.
- Stop fades the sound out for a quarter of a second instead of cutting it.

## [0.1.0] - 2026-12-30

First version.

- Main window, equalizer and playlist, drawn with classic Winamp skins (`.wsz`), each with its
  windowshade mode, and double size.
- A skin of its own, which also fills in for the missing files of others.
- Plays MP3, FLAC, Ogg Vorbis, WAV, AIFF, AAC and M4A (AAC and ALAC).
- 10-band equalizer with preamp, presets and `.eqf` files.
- Spectrum analyzer and oscilloscope.
- Playlists: M3U, M3U8 and PLS, folders, drag and drop, sorting, shuffle and repeat.
- Keyboard shortcuts.
- English and French.
- Updates itself from the GitHub releases (AppImage).
