#!/usr/bin/env python3
"""Print the file version of a Windows executable as a.b.c.d.

Reads the VS_FIXEDFILEINFO block of the exe's version resource (the version
Windows Installer compares when it decides whether to replace a file).
build-msi.sh uses it to check that the MSI's File table carries the same
version as the dolisty.exe it ships.

Usage: exe-version.py <path to .exe>
"""
import struct
import sys

SIGNATURE = struct.pack("<I", 0xFEEF04BD)


def file_version(path):
    data = open(path, "rb").read()
    at = data.find(SIGNATURE)
    if at < 0:
        raise SystemExit(f"{path}: no version resource")
    ms, ls = struct.unpack_from("<II", data, at + 8)
    return f"{ms >> 16}.{ms & 0xFFFF}.{ls >> 16}.{ls & 0xFFFF}"


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    print(file_version(sys.argv[1]))
