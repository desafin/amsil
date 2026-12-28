# vcpkg triplet for the Windows build: static libraries, the usual (DLL) C runtime. Same as vcpkg's
# own x64-windows-static-md, except for x265.
set(VCPKG_TARGET_ARCHITECTURE x64)
set(VCPKG_CRT_LINKAGE dynamic)
set(VCPKG_LIBRARY_LINKAGE static)

# Amsil writes 10-bit HEIF. An x265 library handles one bit depth, and 8 is the default.
if(PORT STREQUAL "x265")
    set(VCPKG_CMAKE_CONFIGURE_OPTIONS "-DHIGH_BIT_DEPTH=ON")
endif()
