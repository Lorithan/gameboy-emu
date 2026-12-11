# SDL3 is built from source by sdl3-sys through CMake. Link it against the
# static C runtime (/MT), as Rust's +crt-static does, in every profile.
set(CMAKE_MSVC_RUNTIME_LIBRARY "MultiThreaded")