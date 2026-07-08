# hbhash

A small SHA-256 command-line tool.

## Windows executables

The `Build standalone Windows executables` GitHub Actions workflow builds two
self-contained executables:

- `hbhash-windows-x86_64.exe` for 64-bit Windows
- `hbhash-windows-x86.exe` for 32-bit Windows

Both executables statically link the MSVC/UCRT runtime. They do not require the
Microsoft Visual C++ Redistributable or another third-party runtime. Like every
native Windows program, they still import DLLs that are part of Windows itself.

Open the workflow run in the repository's **Actions** tab and download the
artifact for the required architecture. Artifacts are retained for 30 days.

Pushing a tag whose name starts with `v` also creates a permanent GitHub Release
containing both executables. For example:

```shell
git tag v0.1.0
git push origin v0.1.0
```

## Usage

Hash a file:

```console
hbhash-windows-x86_64.exe path\to\file
```

Or pipe data through standard input:

```console
echo hello | hbhash-windows-x86_64.exe
```
