# Third-party fonts

The files in `assets/fonts/church-slavonic/` are the unmodified OTF collection
distributed by the
[Slavonic Computing Initiative](https://sci.ponomar.net/fonts.html). The archive
bundled here identifies itself as `fonts-churchslavonic` version 2.4, dated
2025-03-30, and is licensed under the SIL Open Font License 1.1. Its license and
upstream README are included alongside the font files.

The game exposes every complete standalone family in that collection:

- Acathist
- Cathisma
- Fedorovsk
- FiraSlav (regular and bold files are bundled)
- Indiction
- Menaion
- Monomakh
- Oglavie
- Pochaevsk
- Pomorsky
- Ponomar
- Shafarik
- Triodion
- Vertograd
- Vilnius
- Voskresensky

`assets/fonts/experimental/RussianMission/` comes from the separate download on
the same catalogue page. Its README releases the font into the public domain.
The catalogue describes RussianMission as a special-purpose collection of CJK
Slavonic ideographs rather than a standalone text font, so it is archived for
completeness but deliberately excluded from the runtime selector.

The inherited DejaVu Sans Mono fallback and its license are retained in
`assets/` for upstream compatibility; the running game installs the selected
Church Slavonic face as Bevy's default font.
