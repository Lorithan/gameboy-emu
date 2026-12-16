# Third-party notices

`gameboy-emu.exe` contains code written by other people. This file gives
their copyright notices and licence terms. The emulator's own licence is in
`LICENSE`.

The list covers the Windows x64 release, version 0.1.0, and the crates
added since: log, fern and humantime, for the log file, and egui with
the crates and fonts it uses, for the menu. It was made from
`Cargo.lock`, from the source files that SDL's CMake build compiled for this
target, and from the headers those files include.

## Contents

| Component | Version | Licence | Text below |
| --- | --- | --- | --- |
| SDL (Simple DirectMedia Layer) | 3.4.20 | zlib | [zlib](#zlib-licence) |
| Code bundled inside SDL | as shipped with SDL 3.4.20 | zlib, MIT, BSD-3-Clause, Apache-2.0, Sun notice | [Code bundled inside SDL](#code-bundled-inside-sdl) |
| sdl3 (Rust crate) | 0.22.1 | MIT | [MIT](#mit-licence) |
| sdl3-sys (Rust crate) | 0.7.3+SDL-3.4.20 | zlib | [zlib](#zlib-licence) |
| bitflags | 2.13.2 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| libc | 0.2.191 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| serde | 1.0.230 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| serde_core | 1.0.230 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| serde_spanned | 1.1.3 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| toml | 1.2.3+spec-1.1.0 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| toml_datetime | 1.1.3+spec-1.1.0 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| toml_parser | 1.1.7+spec-1.1.0 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| toml_writer | 1.2.0+spec-1.1.0 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| winnow | 1.0.5 | MIT | [MIT](#mit-licence) |
| log | 0.4.35 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| fern | 0.7.1 | MIT | [MIT](#mit-licence) |
| humantime | 2.4.0 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| egui | 0.38.0 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| accesskit | 0.25.2 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| ahash | 0.8.17 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| arrayvec | 0.7.9 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| bytemuck | 1.25.2 | zlib, Apache-2.0 or MIT, used under MIT | [MIT](#mit-licence) |
| cfg-if | 1.0.5 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| color | 0.3.3 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| ecolor | 0.38.1 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| either | 1.19.0 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| emath | 0.38.1 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| epaint | 0.38.1 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| epaint_default_fonts | 0.38.1 | MIT or Apache-2.0, used under MIT; the fonts as below | [MIT](#mit-licence), [Fonts bundled by egui](#fonts-bundled-by-egui) |
| euclid | 0.22.14 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| fearless_simd | 1.3.0 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| foldhash | 0.2.0 | zlib | [zlib](#zlib-licence) |
| font-types | 0.12.7 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| guillotiere | 0.7.0 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| harfrust | 0.15.0 | MIT | [MIT](#mit-licence) |
| hashbrown | 0.17.2 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| itertools | 0.15.0 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| kurbo | 0.13.1 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| linebender_resource_handle | 0.1.1 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| lock_api | 0.4.14 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| nohash-hasher | 0.2.0 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| num-traits | 0.2.19 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| once_cell | 1.21.4 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| parking_lot | 0.12.5 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| parking_lot_core | 0.9.12 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| peniko | 0.6.1 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| polycool | 0.4.0 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| profiling | 1.0.18 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| read-fonts | 0.46.0 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| scopeguard | 1.2.0 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| self_cell | 1.3.0 | Apache-2.0 or GPL-2.0, used under Apache-2.0 | [Apache 2.0](#apache-licence-20) |
| skrifa | 0.49.0 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| smallvec | 1.16.6 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| stable_deref_trait | 1.2.1 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| thiserror | 2.0.21 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| unicode-general-category | 1.1.0 | Apache-2.0 | [Apache 2.0](#apache-licence-20) |
| unicode-properties | 0.1.5 | MIT or Apache-2.0, used under MIT; Unicode-3.0 for its Unicode data | [MIT](#mit-licence), [Unicode](#unicode-licence-v3) |
| unicode-segmentation | 1.14.0 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| uuid | 1.29.3 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| vello_common | 0.4.0 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| vello_cpu | 0.4.0 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| windows-link | 0.2.1 | MIT or Apache-2.0, used under MIT | [MIT](#mit-licence) |
| yoke | 0.8.4 | Unicode-3.0 | [Unicode](#unicode-licence-v3) |
| zerocopy | 0.8.66 | BSD-2-Clause, Apache-2.0 or MIT, used under MIT | [MIT](#mit-licence) |
| zerofrom | 0.1.8 | Unicode-3.0 | [Unicode](#unicode-licence-v3) |
| Hack font (bundled by egui) | 3.003 | MIT; Bitstream Vera Licence | [Fonts bundled by egui](#fonts-bundled-by-egui) |
| Ubuntu Light font (bundled by egui) | 0.83 | Ubuntu Font Licence 1.0 | [Fonts bundled by egui](#fonts-bundled-by-egui) |
| egui-icons font, a subset of emoji-icon-font (bundled by egui) | 1.1 | MIT | [Fonts bundled by egui](#fonts-bundled-by-egui) |
| Rust standard library | Rust 1.100.0 | MIT or Apache-2.0, used under MIT; compiler-builtins as below | [Rust standard library](#rust-standard-library) |

The build also uses crates that run only while compiling and are not part of
the executable: serde_derive, proc-macro2, quote, syn, unicode-ident,
bytemuck_derive, fearless_simd_macros, synstructure, thiserror-impl,
yoke-derive and zerofrom-derive.

## SDL

SDL 3.4.20 is built from source by the sdl3-sys crate and linked into the
executable.

```text
Copyright (C) 1997-2026 Sam Lantinga <slouken@libsdl.org>
```

Licence: [zlib](#zlib-licence).

## Code bundled inside SDL

SDL includes code from other authors. These parts are compiled into the
Windows build.

### zlib-licensed parts

Each of these is under the [zlib licence](#zlib-licence), with the
copyright shown.

| Part | Files | Copyright |
| --- | --- | --- |
| Valve controller support | `src/joystick/controller_type.c`, `controller_list.h`, `hidapi/steam/*.h` | Copyright (C) Valve Corporation; Copyright (C) 2020, 2021 Valve Corporation |
| Logitech wheel support | `src/joystick/hidapi/SDL_hidapi_lg4ff.c`, `src/haptic/hidapi/SDL_hidapihaptic_lg4ff.c` | Copyright (C) 2025 Simon Wood; Copyright (C) 2025 Michal Malý; Copyright (C) 2025 Bernat Arlandis; Copyright (C) 2025 Katharine Chui |
| HIDAPI haptics | `src/haptic/hidapi/SDL_hidapihaptic.c` | Copyright (C) 2025 Katharine Chui |
| SInput controller support | `src/joystick/hidapi/SDL_hidapi_sinput.c` | Copyright (C) 2025 Mitchell Cairns |
| Steam Deck support | `src/joystick/hidapi/SDL_hidapi_steamdeck.c` | Copyright (C) 2023 Max Maisel |
| Zuiki controller support | `src/joystick/hidapi/SDL_hidapi_zuiki.c` | Copyright (C) 2025 Zuiki Inc. |
| Surface rotation, from SDL_gfx | `src/video/SDL_rotate.c` | Copyright (C) 2001-2011 Andreas Schiffler |
| Sorting | `src/stdlib/SDL_qsort.c` | Copyright (c) 1998-2021 Gareth McCaughan |
| Vulkan header | `include/SDL3/SDL_vulkan.h` | Copyright (C) 2017, Mark Callow |

### Math library (libm)

SDL's math functions in `src/libm` come from FreeBSD's msun library.
`s_isinf.c` and `s_isinff.c` are public domain. The other files carry this
notice:

```text
Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.

Developed at SunPro, a Sun Microsystems, Inc. business.
Permission to use, copy, modify, and distribute this
software is freely granted, provided that this notice
is preserved.
```

### HIDAPI

SDL's controller support uses HIDAPI (`src/hidapi`, including its Windows
backend). HIDAPI lets its user choose among the GPL v3, a BSD-style licence
and its original licence. This release uses it under the BSD-style licence:

```text
Copyright (c) 2010, Alan Ott, Signal 11 Software
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

    * Redistributions of source code must retain the above copyright notice,
      this list of conditions and the following disclaimer.
    * Redistributions in binary form must reproduce the above copyright
      notice, this list of conditions and the following disclaimer in the
      documentation and/or other materials provided with the distribution.
    * Neither the name of Signal 11 Software nor the names of its
      contributors may be used to endorse or promote products derived from
      this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE
LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR
CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF
SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN
CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
POSSIBILITY OF SUCH DAMAGE.
```

### yuv2rgb

SDL's YUV conversion (`src/video/yuv2rgb`):

```text
Copyright (c) 2016, Adrien Descamps
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

* Redistributions of source code must retain the above copyright notice, this
  list of conditions and the following disclaimer.

* Redistributions in binary form must reproduce the above copyright notice,
  this list of conditions and the following disclaimer in the documentation
  and/or other materials provided with the distribution.

* Neither the name of yuv2rgb nor the names of its
  contributors may be used to endorse or promote products derived from
  this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

### stb_image

SDL's image loader (`src/video/stb_image.h`, v2.30) is available as public
domain or under the MIT licence. This release uses it under the
[MIT licence](#mit-licence):

```text
Copyright (c) 2017 Sean Barrett
```

### Graphics API headers

SDL compiles in headers that describe the graphics APIs it can use. They
contribute declarations and constants to the build.

- **OpenGL and OpenGL ES headers** (`include/SDL3/SDL_opengl_glext.h`,
  `SDL_opengles2_*.h`, `src/video/khronos/GLES2`, `GLES3`): Copyright
  2013-2020 The Khronos Group Inc. [MIT licence](#mit-licence).
- **Khronos platform header** (`khrplatform.h`):

  ```text
  Copyright (c) 2008-2018 The Khronos Group Inc.

  Permission is hereby granted, free of charge, to any person obtaining a
  copy of this software and/or associated documentation files (the
  "Materials"), to deal in the Materials without restriction, including
  without limitation the rights to use, copy, modify, merge, publish,
  distribute, sublicense, and/or sell copies of the Materials, and to
  permit persons to whom the Materials are furnished to do so, subject to
  the following conditions:

  The above copyright notice and this permission notice shall be included
  in all copies or substantial portions of the Materials.

  THE MATERIALS ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
  EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
  MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
  IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
  CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,
  TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE
  MATERIALS OR THE USE OR OTHER DEALINGS IN THE MATERIALS.
  ```

- **EGL and Vulkan headers** (`src/video/khronos/EGL`, `vulkan`,
  `vk_video`): Copyright 2007-2024 The Khronos Group Inc.
  [Apache License 2.0](#apache-licence-20).
- **OpenGL header** (`include/SDL3/SDL_opengl.h`), in part from Mesa:
  Copyright (C) 1999-2006 Brian Paul; Copyright (C) 2009 VMware, Inc.
  [MIT licence](#mit-licence).
- **Direct3D 12 header** (`src/video/directx/d3d12.h`): Copyright (c)
  Microsoft Corporation. [MIT licence](#mit-licence).

## Rust crates

These crates are compiled into the executable. Where a crate offers MIT or
Apache-2.0, this release uses it under MIT.

| Crate | Copyright |
| --- | --- |
| sdl3 | Copyright (c) 2013 Mozilla Foundation |
| sdl3-sys | (C) 2024-2025 Maia S Ravn (zlib, see [zlib](#zlib-licence)) |
| bitflags | Copyright (c) 2014 The Rust Project Developers |
| libc | Copyright (c) The Rust Project Developers |
| serde, serde_core | The serde authors, including Erick Tryzelaar and David Tolnay |
| serde_spanned, toml, toml_datetime, toml_parser, toml_writer | Copyright (c) Individual contributors |
| winnow | The winnow authors |
| log | Copyright (c) 2014 The Rust Project Developers |
| fern | Copyright (c) 2014-2017 David Ross |
| humantime | Copyright (c) 2016 The humantime Developers; includes parts of http date, Copyright (c) 2016 Pyfisch, and portions of musl libc, Copyright © 2005-2013 Rich Felker |
| accesskit | Copyright 2021 The AccessKit Authors |
| ahash | Copyright (c) 2018 Tom Kaitchuck |
| arrayvec | Copyright (c) Ulrik Sverdrup "bluss" 2015-2023 |
| bytemuck | Copyright (c) 2019 Daniel "Lokathor" Gee |
| cfg-if | Copyright (c) 2014 Alex Crichton |
| color | Copyright 2024 the Color Authors |
| egui, ecolor, emath, epaint, epaint_default_fonts | Copyright (c) 2018-2021 Emil Ernerfeldt |
| either | Copyright (c) 2015, the either authors |
| euclid | Copyright (c) 2012-2013 Mozilla Foundation |
| fearless_simd, kurbo, peniko, polycool | Copyright (c) 2018 Raph Levien |
| foldhash | Copyright (c) 2024 Orson Peters (zlib, see [zlib](#zlib-licence)) |
| font-types, read-fonts, skrifa | Copyright (c) 2019 Fontations Developers |
| guillotiere | Copyright (c) 2019 Nicolas Silva |
| harfrust | Copyright (c) HarfBuzz developers; Copyright (c) 2020 Yevhenii Reizner |
| hashbrown | Copyright (c) 2016 Amanieu d'Antras |
| itertools | Copyright (c) 2015, the itertools authors |
| linebender_resource_handle | Copyright 2022 the Raw Resource Handle Authors |
| lock_api, parking_lot, parking_lot_core | Copyright (c) 2016 The Rust Project Developers |
| nohash-hasher | Copyright 2018 Parity Technologies (UK) Ltd. |
| num-traits | Copyright (c) 2014 The Rust Project Developers |
| once_cell | The once_cell authors, including Aleksey Kladov |
| profiling | Copyright (c) 2020 Philip Degarmo and other contributors |
| scopeguard | Copyright (c) 2016-2019 Ulrik Sverdrup "bluss" and scopeguard developers |
| self_cell | The self_cell authors, including Lukas Bergdoll (Apache-2.0, see [Apache 2.0](#apache-licence-20)) |
| smallvec | Copyright (c) 2018 The Servo Project Developers |
| stable_deref_trait | Copyright (c) 2017 Robert Grosse |
| thiserror | The thiserror authors, including David Tolnay |
| unicode-general-category | YesLogic Pty. Ltd. (Apache-2.0, see [Apache 2.0](#apache-licence-20)) |
| unicode-properties | Copyright (c) 2015 The Rust Project Developers; its Unicode data Copyright © 1991-2026 Unicode, Inc. (see [Unicode](#unicode-licence-v3)) |
| unicode-segmentation | Copyright (c) 2015 The Rust Project Developers |
| uuid | Copyright (c) 2014 The Rust Project Developers; Copyright (c) 2018 Ashley Mannix, Christopher Armstrong, Dylan DPC, Hunar Roop Kahlon |
| vello_common, vello_cpu | Copyright 2020 the Vello Authors |
| windows-link | Copyright (c) Microsoft Corporation. |
| yoke, zerofrom | Copyright © 2020-2024 Unicode, Inc. (see [Unicode](#unicode-licence-v3)) |
| zerocopy | Copyright 2019 The Fuchsia Authors |

## Fonts bundled by egui

egui embeds these fonts in the executable to draw the menu's text. The
emoji fonts egui can also bundle (Noto Emoji and the full emoji-icon-font)
are behind a feature this build does not enable, so they are not included.

### Hack 3.003

Copyright (c) 2018 Source Foundry Authors. Bitstream Vera Sans Mono
Copyright (c) 2003 by Bitstream, Inc. All Rights Reserved. The notice
shipped with the font:

```text
The work in the Hack project is Copyright 2018 Source Foundry Authors and licensed under the MIT License

The work in the DejaVu project was committed to the public domain.

Bitstream Vera Sans Mono Copyright 2003 Bitstream Inc. and licensed under the Bitstream Vera License with Reserved Font Names "Bitstream" and "Vera"
MIT License

Copyright (c) 2018 Source Foundry Authors

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
BITSTREAM VERA LICENSE

Copyright (c) 2003 by Bitstream, Inc. All Rights Reserved. Bitstream Vera is a trademark of Bitstream, Inc.

Permission is hereby granted, free of charge, to any person obtaining a copy of the fonts accompanying this license ("Fonts") and associated documentation files (the "Font Software"), to reproduce and distribute the Font Software, including without limitation the rights to use, copy, merge, publish, distribute, and/or sell copies of the Font Software, and to permit persons to whom the Font Software is furnished to do so, subject to the following conditions:

The above copyright and trademark notices and this permission notice shall be included in all copies of one or more of the Font Software typefaces.

The Font Software may be modified, altered, or added to, and in particular the designs of glyphs or characters in the Fonts may be modified and additional glyphs or characters may be added to the Fonts, only if the fonts are renamed to names not containing either the words "Bitstream" or the word "Vera".

This License becomes null and void to the extent applicable to Fonts or Font Software that has been modified and is distributed under the "Bitstream Vera" names.

The Font Software may be sold as part of a larger software package but no copy of one or more of the Font Software typefaces may be sold by itself.

THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL BITSTREAM OR THE GNOME FOUNDATION BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM OTHER DEALINGS IN THE FONT SOFTWARE.

Except as contained in this notice, the names of Gnome, the Gnome Foundation, and Bitstream Inc., shall not be used in advertising or otherwise to promote the sale, use or other dealings in this Font Software without prior written authorization from the Gnome Foundation or Bitstream Inc., respectively. For further information, contact: fonts at gnome dot org.
```

### Ubuntu Light 0.83

Copyright 2011 Canonical Ltd. Licensed under the
[Ubuntu Font Licence 1.0](#ubuntu-font-licence-10).

### egui-icons 1.1

A five-glyph subset of emoji-icon-font, made by the egui authors. Its
licence is emoji-icon-font's:

```text
MIT License

Copyright (c) 2014 John Slegers

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
```

## Rust standard library

The Rust standard library (std, core, alloc and their dependencies:
hashbrown, rustc-demangle, cfg-if, windows-link and compiler-builtins) is
linked into the executable. Copyrights in it are held by the Rust Project
Contributors. It is used under the [MIT licence](#mit-licence).
compiler-builtins is available under the MIT licence and the Apache License
2.0 with the LLVM exception; the LLVM exception does not require these
notices for compiled code.

## Licence texts

### zlib licence

Applies to SDL, sdl3-sys, foldhash and the
[zlib-licensed parts](#zlib-licensed-parts) of SDL, each with its own
copyright line given above.

```text
This software is provided 'as-is', without any express or implied
warranty.  In no event will the authors be held liable for any damages
arising from the use of this software.

Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it
freely, subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not
   claim that you wrote the original software. If you use this software
   in a product, an acknowledgment in the product documentation would be
   appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be
   misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
```

### MIT licence

Applies to each component above that is marked MIT, with its own copyright
line given above.

```text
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

### Apache Licence 2.0

Applies to the Khronos EGL and Vulkan headers, and to the self_cell and
unicode-general-category crates.

```text
                              Apache License
                        Version 2.0, January 2004
                     http://www.apache.org/licenses/

TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

1. Definitions.

   "License" shall mean the terms and conditions for use, reproduction,
   and distribution as defined by Sections 1 through 9 of this document.

   "Licensor" shall mean the copyright owner or entity authorized by
   the copyright owner that is granting the License.

   "Legal Entity" shall mean the union of the acting entity and all
   other entities that control, are controlled by, or are under common
   control with that entity. For the purposes of this definition,
   "control" means (i) the power, direct or indirect, to cause the
   direction or management of such entity, whether by contract or
   otherwise, or (ii) ownership of fifty percent (50%) or more of the
   outstanding shares, or (iii) beneficial ownership of such entity.

   "You" (or "Your") shall mean an individual or Legal Entity
   exercising permissions granted by this License.

   "Source" form shall mean the preferred form for making modifications,
   including but not limited to software source code, documentation
   source, and configuration files.

   "Object" form shall mean any form resulting from mechanical
   transformation or translation of a Source form, including but
   not limited to compiled object code, generated documentation,
   and conversions to other media types.

   "Work" shall mean the work of authorship, whether in Source or
   Object form, made available under the License, as indicated by a
   copyright notice that is included in or attached to the work
   (an example is provided in the Appendix below).

   "Derivative Works" shall mean any work, whether in Source or Object
   form, that is based on (or derived from) the Work and for which the
   editorial revisions, annotations, elaborations, or other modifications
   represent, as a whole, an original work of authorship. For the purposes
   of this License, Derivative Works shall not include works that remain
   separable from, or merely link (or bind by name) to the interfaces of,
   the Work and Derivative Works thereof.

   "Contribution" shall mean any work of authorship, including
   the original version of the Work and any modifications or additions
   to that Work or Derivative Works thereof, that is intentionally
   submitted to Licensor for inclusion in the Work by the copyright owner
   or by an individual or Legal Entity authorized to submit on behalf of
   the copyright owner. For the purposes of this definition, "submitted"
   means any form of electronic, verbal, or written communication sent
   to the Licensor or its representatives, including but not limited to
   communication on electronic mailing lists, source code control systems,
   and issue tracking systems that are managed by, or on behalf of, the
   Licensor for the purpose of discussing and improving the Work, but
   excluding communication that is conspicuously marked or otherwise
   designated in writing by the copyright owner as "Not a Contribution."

   "Contributor" shall mean Licensor and any individual or Legal Entity
   on behalf of whom a Contribution has been received by Licensor and
   subsequently incorporated within the Work.

2. Grant of Copyright License. Subject to the terms and conditions of
   this License, each Contributor hereby grants to You a perpetual,
   worldwide, non-exclusive, no-charge, royalty-free, irrevocable
   copyright license to reproduce, prepare Derivative Works of,
   publicly display, publicly perform, sublicense, and distribute the
   Work and such Derivative Works in Source or Object form.

3. Grant of Patent License. Subject to the terms and conditions of
   this License, each Contributor hereby grants to You a perpetual,
   worldwide, non-exclusive, no-charge, royalty-free, irrevocable
   (except as stated in this section) patent license to make, have made,
   use, offer to sell, sell, import, and otherwise transfer the Work,
   where such license applies only to those patent claims licensable
   by such Contributor that are necessarily infringed by their
   Contribution(s) alone or by combination of their Contribution(s)
   with the Work to which such Contribution(s) was submitted. If You
   institute patent litigation against any entity (including a
   cross-claim or counterclaim in a lawsuit) alleging that the Work
   or a Contribution incorporated within the Work constitutes direct
   or contributory patent infringement, then any patent licenses
   granted to You under this License for that Work shall terminate
   as of the date such litigation is filed.

4. Redistribution. You may reproduce and distribute copies of the
   Work or Derivative Works thereof in any medium, with or without
   modifications, and in Source or Object form, provided that You
   meet the following conditions:

   (a) You must give any other recipients of the Work or
       Derivative Works a copy of this License; and

   (b) You must cause any modified files to carry prominent notices
       stating that You changed the files; and

   (c) You must retain, in the Source form of any Derivative Works
       that You distribute, all copyright, patent, trademark, and
       attribution notices from the Source form of the Work,
       excluding those notices that do not pertain to any part of
       the Derivative Works; and

   (d) If the Work includes a "NOTICE" text file as part of its
       distribution, then any Derivative Works that You distribute must
       include a readable copy of the attribution notices contained
       within such NOTICE file, excluding those notices that do not
       pertain to any part of the Derivative Works, in at least one
       of the following places: within a NOTICE text file distributed
       as part of the Derivative Works; within the Source form or
       documentation, if provided along with the Derivative Works; or,
       within a display generated by the Derivative Works, if and
       wherever such third-party notices normally appear. The contents
       of the NOTICE file are for informational purposes only and
       do not modify the License. You may add Your own attribution
       notices within Derivative Works that You distribute, alongside
       or as an addendum to the NOTICE text from the Work, provided
       that such additional attribution notices cannot be construed
       as modifying the License.

   You may add Your own copyright statement to Your modifications and
   may provide additional or different license terms and conditions
   for use, reproduction, or distribution of Your modifications, or
   for any such Derivative Works as a whole, provided Your use,
   reproduction, and distribution of the Work otherwise complies with
   the conditions stated in this License.

5. Submission of Contributions. Unless You explicitly state otherwise,
   any Contribution intentionally submitted for inclusion in the Work
   by You to the Licensor shall be under the terms and conditions of
   this License, without any additional terms or conditions.
   Notwithstanding the above, nothing herein shall supersede or modify
   the terms of any separate license agreement you may have executed
   with Licensor regarding such Contributions.

6. Trademarks. This License does not grant permission to use the trade
   names, trademarks, service marks, or product names of the Licensor,
   except as required for reasonable and customary use in describing the
   origin of the Work and reproducing the content of the NOTICE file.

7. Disclaimer of Warranty. Unless required by applicable law or
   agreed to in writing, Licensor provides the Work (and each
   Contributor provides its Contributions) on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
   implied, including, without limitation, any warranties or conditions
   of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
   PARTICULAR PURPOSE. You are solely responsible for determining the
   appropriateness of using or redistributing the Work and assume any
   risks associated with Your exercise of permissions under this License.

8. Limitation of Liability. In no event and under no legal theory,
   whether in tort (including negligence), contract, or otherwise,
   unless required by applicable law (such as deliberate and grossly
   negligent acts) or agreed to in writing, shall any Contributor be
   liable to You for damages, including any direct, indirect, special,
   incidental, or consequential damages of any character arising as a
   result of this License or out of the use or inability to use the
   Work (including but not limited to damages for loss of goodwill,
   work stoppage, computer failure or malfunction, or any and all
   other commercial damages or losses), even if such Contributor
   has been advised of the possibility of such damages.

9. Accepting Warranty or Additional Liability. While redistributing
   the Work or Derivative Works thereof, You may choose to offer,
   and charge a fee for, acceptance of support, warranty, indemnity,
   or other liability obligations and/or rights consistent with this
   License. However, in accepting such obligations, You may act only
   on Your own behalf and on Your sole responsibility, not on behalf
   of any other Contributor, and only if You agree to indemnify,
   defend, and hold each Contributor harmless for any liability
   incurred by, or claims asserted against, such Contributor by reason
   of your accepting any such warranty or additional liability.

END OF TERMS AND CONDITIONS

APPENDIX: How to apply the Apache License to your work.

   To apply the Apache License to your work, attach the following
   boilerplate notice, with the fields enclosed by brackets "[]"
   replaced with your own identifying information. (Don't include
   the brackets!)  The text should be enclosed in the appropriate
   comment syntax for the file format. We also recommend that a
   file or class name and description of purpose be included on the
   same "printed page" as the copyright notice for easier
   identification within third-party archives.

Copyright [yyyy] [name of copyright owner]

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

	http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
```

### Unicode licence V3

Applies to yoke, zerofrom and the Unicode data in unicode-properties, with
the copyright lines given above. The text as shipped with yoke:

```text
UNICODE LICENSE V3

COPYRIGHT AND PERMISSION NOTICE

Copyright © 2020-2024 Unicode, Inc.

NOTICE TO USER: Carefully read the following legal agreement. BY
DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING DATA FILES, AND/OR
SOFTWARE, YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
TERMS AND CONDITIONS OF THIS AGREEMENT. IF YOU DO NOT AGREE, DO NOT
DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE THE DATA FILES OR SOFTWARE.

Permission is hereby granted, free of charge, to any person obtaining a
copy of data files and any associated documentation (the "Data Files") or
software and any associated documentation (the "Software") to deal in the
Data Files or Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, and/or sell
copies of the Data Files or Software, and to permit persons to whom the
Data Files or Software are furnished to do so, provided that either (a)
this copyright and permission notice appear with all copies of the Data
Files or Software, or (b) this copyright and permission notice appear in
associated Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY
KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
THIRD PARTY RIGHTS.

IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS NOTICE
BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL DAMAGES,
OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS,
WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THE DATA
FILES OR SOFTWARE.

Except as contained in this notice, the name of a copyright holder shall
not be used in advertising or otherwise to promote the sale, use or other
dealings in these Data Files or Software without prior written
authorization of the copyright holder.

SPDX-License-Identifier: Unicode-3.0

—

Portions of ICU4X may have been adapted from ICU4C and/or ICU4J.
ICU 1.8.1 to ICU 57.1 © 1995-2016 International Business Machines Corporation and others.
```

### Ubuntu Font Licence 1.0

Applies to the Ubuntu Light font.

```text
-------------------------------
UBUNTU FONT LICENCE Version 1.0
-------------------------------

PREAMBLE
This licence allows the licensed fonts to be used, studied, modified and
redistributed freely. The fonts, including any derivative works, can be
bundled, embedded, and redistributed provided the terms of this licence
are met. The fonts and derivatives, however, cannot be released under
any other licence. The requirement for fonts to remain under this
licence does not require any document created using the fonts or their
derivatives to be published under this licence, as long as the primary
purpose of the document is not to be a vehicle for the distribution of
the fonts.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this licence and clearly marked as such. This may
include source files, build scripts and documentation.

"Original Version" refers to the collection of Font Software components
as received under this licence.

"Modified Version" refers to any derivative made by adding to, deleting,
or substituting -- in part or in whole -- any of the components of the
Original Version, by changing formats or by porting the Font Software to
a new environment.

"Copyright Holder(s)" refers to all individuals and companies who have a
copyright ownership of the Font Software.

"Substantially Changed" refers to Modified Versions which can be easily
identified as dissimilar to the Font Software by users of the Font
Software comparing the Original Version with the Modified Version.

To "Propagate" a work means to do anything with it that, without
permission, would make you directly or secondarily liable for
infringement under applicable copyright law, except executing it on a
computer or modifying a private copy. Propagation includes copying,
distribution (with or without modification and with or without charging
a redistribution fee), making available to the public, and in some
countries other activities as well.

PERMISSION & CONDITIONS
This licence does not grant any rights under trademark law and all such
rights are reserved.

Permission is hereby granted, free of charge, to any person obtaining a
copy of the Font Software, to propagate the Font Software, subject to
the below conditions:

1) Each copy of the Font Software must contain the above copyright
notice and this licence. These can be included either as stand-alone
text files, human-readable headers or in the appropriate machine-
readable metadata fields within text or binary files as long as those
fields can be easily viewed by the user.

2) The font name complies with the following:
(a) The Original Version must retain its name, unmodified.
(b) Modified Versions which are Substantially Changed must be renamed to
avoid use of the name of the Original Version or similar names entirely.
(c) Modified Versions which are not Substantially Changed must be
renamed to both (i) retain the name of the Original Version and (ii) add
additional naming elements to distinguish the Modified Version from the
Original Version. The name of such Modified Versions must be the name of
the Original Version, with "derivative X" where X represents the name of
the new work, appended to that name.

3) The name(s) of the Copyright Holder(s) and any contributor to the
Font Software shall not be used to promote, endorse or advertise any
Modified Version, except (i) as required by this licence, (ii) to
acknowledge the contribution(s) of the Copyright Holder(s) or (iii) with
their explicit written permission.

4) The Font Software, modified or unmodified, in part or in whole, must
be distributed entirely under this licence, and must not be distributed
under any other licence. The requirement for fonts to remain under this
licence does not affect any document created using the Font Software,
except any version of the Font Software extracted from a document
created using the Font Software may only be distributed under this
licence.

TERMINATION
This licence becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM OTHER
DEALINGS IN THE FONT SOFTWARE.
```
