# Third-party licences

The project's own code is under the [AGPL-3.0 licence](LICENSE). The dashboard in `ui/` is
built into the desktop app and the Docker image, and ships the fonts, the icons and the components below.

## Inter (font)

- Inter, variable font (weight axis, normal style), from the npm package
  `@fontsource-variable/inter`: WOFF2 files for the Latin, Latin Extended, Cyrillic,
  Cyrillic Extended, Greek, Greek Extended and Vietnamese subsets.
- Copyright 2016 The Inter Project Authors (https://github.com/rsms/inter).
- Licence: SIL Open Font License 1.1, [text below](#sil-open-font-license-11).

## The fonts of the day's summary

- The picture of the day's summary is drawn with fonts built into the app, from
  [miner-kit](https://github.com/SunkwiBOT/miner-kit)'s `src/summary/fonts`, each cut down to the
  characters it needs and to one or two weights.
- Inter, as above.
- Noto Sans Arabic, Copyright 2022 The Noto Project Authors
  (https://github.com/notofonts/arabic), and Noto Sans Thai, Copyright 2022 The Noto Project Authors
  (https://github.com/notofonts/thai).
- Noto Sans CJK SC and JP, Copyright 2014-2021 Adobe (http://www.adobe.com/), with Reserved Font
  Name "Source".
- Licence: SIL Open Font License 1.1, [text below](#sil-open-font-license-11).

## text-security (font)

- The `text-security-disc` font (WOFF2), from the npm package `text-security`: the dots
  that stand for the characters of a hidden field.
- By Oskari Noppa (https://github.com/noppa/text-security).
- Licence: SIL Open Font License 1.1, [text below](#sil-open-font-license-11).

## Lucide (icons)

- Icons from the npm package `@lucide/svelte`, and Lucide icon paths copied into
  [miner-kit](https://github.com/SunkwiBOT/miner-kit)'s `ui/src/components/ui/Icon.svelte` and `src/summary/draw.rs`.
- Copyright (c) 2026 Lucide Icons and Contributors. Licence: ISC,
  [text below](#isc-license-lucide).
- The Lucide icons derived from Feather are also Copyright (c) 2013-present Cole Bemis,
  under the MIT licence, [text below](#mit-license-feather).

## shadcn-svelte (components)

- The components in [miner-kit](https://github.com/SunkwiBOT/miner-kit)'s `ui/src/lib/components/ui` are copied from
  [shadcn-svelte](https://shadcn-svelte.com), then changed.
- Copyright (c) 2023 Hunter Johnston, CokaKoala and shadcn. Licence: MIT,
  [text below](#mit-license-shadcn-svelte).

## Account pictures

- The pictures the app draws at random for an account are DiceBear's
  [Identicon](https://www.dicebear.com/styles/identicon) (CC0-1.0), drawn from a seed by the rules
  of `@dicebear/core`, Copyright (c) 2026 Florian Körner, under the MIT licence,
  [text below](#mit-license-dicebear). The drawing itself is written again in
  [miner-kit](https://github.com/SunkwiBOT/miner-kit)'s `src/chosen_avatar.rs` and
  `ui/src/lib/accounts/chosen-avatar.ts`.

## Brand marks

- The Discord, Telegram and ntfy marks in [miner-kit](https://github.com/SunkwiBOT/miner-kit)'s `ui/src/components/ui/Icon.svelte` and the
  Chrome Web Store mark in `ui/src/lib/browsers/logos/chrome-web-store.svg` come from
  [Simple Icons](https://simpleicons.org) (CC0-1.0).
- Chrome, Brave, Edge, Opera, Vivaldi, Helium, Firefox, the Chrome Web Store and Cookie-Editor,
  and their logos in `ui/src/lib/browsers/logos/`, are trademarks of their owners, shown only to
  name where Account Token and Cookie-Editor install from. Cookie-Editor's logo
  (`cookie-editor.svg`) is from [Cookie-Editor](https://github.com/Moustachauve/cookie-editor),
  under the GPL-3.0 licence.
- Twitch, Kick, Discord, Telegram, ntfy and GitHub, and their marks, are trademarks of their
  owners. The app shows them only to name those services. This project is not affiliated
  with Kick.

## The author's artwork

The app logo (`ui/public/logo.svg`, the PNG pictures in `ui/public/`,
`src-tauri/icons/`, `miner-core/assets/notify-test/logo.png`) and the logos of the
author's other projects in [miner-kit](https://github.com/SunkwiBOT/miner-kit)'s `ui/src/lib/brands/logos/` (Twitch Alerts,
Kick Alerts, Tickets, the DropsAlerts channel) are by the author, Sunkwi, and are under the project's licence unless
stated otherwise.

## Code published under the MIT licence

Kick Miner up to 1.2.0 was published under the MIT licence. Those versions
stay under it, and their code in this one keeps its notice, [text below](#mit-license-kick-miner-up-to-120).

The Home Assistant integration (`custom_components/`) is also published in
[its own repository](https://github.com/SunkwiBOT/home-assistant-kick-miner), under the MIT licence.

## Libraries

The Rust crates and npm packages compiled into the app are under permissive licences
(mostly MIT and Apache-2.0, also ISC, BSD, Zlib, Unicode-3.0 and similar), plus a few
crates under MPL-2.0, used unmodified. Each package ships its own licence text;
`cargo metadata` lists the crates of `Cargo.lock`, and `package-lock.json` gives the
licence of each npm package.

## Licence texts

### SIL Open Font License 1.1

Copyright 2016 The Inter Project Authors (https://github.com/rsms/inter)

```text
-----------------------------------------------------------
SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007
-----------------------------------------------------------

PREAMBLE
The goals of the Open Font License (OFL) are to stimulate worldwide
development of collaborative font projects, to support the font creation
efforts of academic and linguistic communities, and to provide a free and
open framework in which fonts may be shared and improved in partnership
with others.

The OFL allows the licensed fonts to be used, studied, modified and
redistributed freely as long as they are not sold by themselves. The
fonts, including any derivative works, can be bundled, embedded,
redistributed and/or sold with any software provided that any reserved
names are not used by derivative works. The fonts and derivatives,
however, cannot be released under any other type of license. The
requirement for fonts to remain under this license does not apply
to any document created using the fonts or their derivatives.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this license and clearly marked as such. This may
include source files, build scripts and documentation.

"Reserved Font Name" refers to any names specified as such after the
copyright statement(s).

"Original Version" refers to the collection of Font Software components as
distributed by the Copyright Holder(s).

"Modified Version" refers to any derivative made by adding to, deleting,
or substituting -- in part or in whole -- any of the components of the
Original Version, by changing formats or by porting the Font Software to a
new environment.

"Author" refers to any designer, engineer, programmer, technical
writer or other person who contributed to the Font Software.

PERMISSION & CONDITIONS
Permission is hereby granted, free of charge, to any person obtaining
a copy of the Font Software, to use, study, copy, merge, embed, modify,
redistribute, and sell modified and unmodified copies of the Font
Software, subject to the following conditions:

1) Neither the Font Software nor any of its individual components,
in Original or Modified Versions, may be sold by itself.

2) Original or Modified Versions of the Font Software may be bundled,
redistributed and/or sold with any software, provided that each copy
contains the above copyright notice and this license. These can be
included either as stand-alone text files, human-readable headers or
in the appropriate machine-readable metadata fields within text or
binary files as long as those fields can be easily viewed by the user.

3) No Modified Version of the Font Software may use the Reserved Font
Name(s) unless explicit written permission is granted by the corresponding
Copyright Holder. This restriction only applies to the primary font name as
presented to the users.

4) The name(s) of the Copyright Holder(s) or the Author(s) of the Font
Software shall not be used to promote, endorse or advertise any
Modified Version, except to acknowledge the contribution(s) of the
Copyright Holder(s) and the Author(s) or with their explicit written
permission.

5) The Font Software, modified or unmodified, in part or in whole,
must be distributed entirely under this license, and must not be
distributed under any other license. The requirement for fonts to
remain under this license does not apply to any document created
using the Font Software.

TERMINATION
This license becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT
OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM
OTHER DEALINGS IN THE FONT SOFTWARE.
```

### ISC License (Lucide)

```text
ISC License

Copyright (c) 2026 Lucide Icons and Contributors

Permission to use, copy, modify, and/or distribute this software for any
purpose with or without fee is hereby granted, provided that the above
copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES
WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR
ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF
OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
```

### MIT License (Feather)

The following Lucide icons are derived from the Feather project:

airplay, alert-circle, alert-octagon, alert-triangle, aperture, arrow-down-circle, arrow-down-left, arrow-down-right, arrow-down, arrow-left-circle, arrow-left, arrow-right-circle, arrow-right, arrow-up-circle, arrow-up-left, arrow-up-right, arrow-up, at-sign, calendar, cast, check, chevron-down, chevron-left, chevron-right, chevron-up, chevrons-down, chevrons-left, chevrons-right, chevrons-up, circle, clipboard, clock, code, columns, command, compass, corner-down-left, corner-down-right, corner-left-down, corner-left-up, corner-right-down, corner-right-up, corner-up-left, corner-up-right, crosshair, database, divide-circle, divide-square, dollar-sign, download, external-link, feather, frown, hash, headphones, help-circle, info, italic, key, layout, life-buoy, link-2, link, loader, lock, log-in, log-out, maximize, meh, minimize, minimize-2, minus-circle, minus-square, minus, monitor, moon, more-horizontal, more-vertical, move, music, navigation-2, navigation, octagon, pause-circle, percent, plus-circle, plus-square, plus, power, radio, rss, search, server, share, shopping-bag, sidebar, smartphone, smile, square, table-2, tablet, target, terminal, trash-2, trash, triangle, tv, type, upload, x-circle, x-octagon, x-square, x, zoom-in, zoom-out

```text
The MIT License (MIT) (for the icons listed above)

Copyright (c) 2013-present Cole Bemis

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

### MIT License (DiceBear)

```text
MIT License

Copyright (c) 2026 Florian Körner

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

### MIT License (shadcn-svelte)

```text
MIT License

Copyright (c) 2023 Hunter Johnston <https://github.com/huntabyte>
Copyright (c) 2023 CokaKoala <https://github.com/adriangonz97>
Copyright (c) 2023 shadcn

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

### MIT License (Kick Miner up to 1.2.0)

```text
MIT License

Copyright (c) 2026 Sunkwi

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
