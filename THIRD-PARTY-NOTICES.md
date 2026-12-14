# Third-party notices

`gameboy-emu.exe` contains code written by other people. This file gives
their copyright notices and licence terms. The emulator's own licence is in
`LICENSE`.

The list covers the Windows x64 release, version 0.1.0, and the crates
added since (log, fern and humantime, for the log file). It was made from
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
| Rust standard library | Rust 1.100.0 | MIT or Apache-2.0, used under MIT; compiler-builtins as below | [Rust standard library](#rust-standard-library) |

The build also uses crates that run only while compiling and are not part of
the executable: serde_derive, proc-macro2, quote, syn and unicode-ident.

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

Applies to SDL, sdl3-sys and the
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

Applies to the Khronos EGL and Vulkan headers.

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
