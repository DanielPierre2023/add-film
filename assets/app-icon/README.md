# ADD Film app icon

The ADD brand mark for ADD Film, made by ADD Individual Solutions Ltd: the letters "ADD" in white
over a gold bar, on a rounded navy tile, in the ADD brand colours (navy `#0504AA`, gold `#E8A731`
fading to `#C48A18`). It is the same mark as ADD Craft's. It replaces FilmCraft's owl icon, which
is not part of this fork.

The letters are outlines of the glyphs "A" and "D" from **Fraunces** ExtraBold (800), converted to
paths so no font is embedded or needed at runtime. Fraunces is Copyright 2020 The Fraunces Project
Authors (github.com/undercasetype/Fraunces) and licensed under the SIL Open Font License 1.1, which
allows its glyphs to be used in artwork such as logos and icons. The icon itself is covered by the
repository's MIT OR Apache-2.0 license; the ADD name and mark are ADD Individual Solutions Ltd's.

## Files

- `add-film.svg`: the master SVG (512 grid, corner radius 110). `add-film-small.svg` is the same
  file and is copied to the hicolor scalable icon.
- `add-film-1024.png`, `add-film.ico` (16–256 px), `add-film.icns`: renders for the platforms.
- `add-film-macos-512.png`: the runtime macOS Dock icon, on Apple's icon grid (tile body 824 of
  1024 px).
- `hicolor/<size>/apps/com.addindividualsolutions.add-film.png`: Linux theme icons, 16–512 px.
- `add-film-nightly*`: the Nightly channel's variant, the same mark on a darker navy tile
  (`#02015C`).
- `apps/add-film-web/web/favicon.png`: the web app's favicon, 128 px.

All renders come from the same geometry as the SVG (`packaging/icons.sh`).
