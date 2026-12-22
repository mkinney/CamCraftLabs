#!/usr/bin/env python3
"""Allowlisted lane outputs; Python tarfile documentation supplies archive semantics."""
import pathlib
import sys
import tarfile


def extract(stream, kind, programs, destination):
    """Read regular output files only; never extract archive-provided paths or links."""
    required = set()
    allowed = set()
    for program in programs:
        path = pathlib.PurePosixPath(program)
        if not program or path.is_absolute() or '..' in path.parts:
            raise ValueError('invalid program path')
        suffixes = ['.canon'] if kind == 'rs274' else ['.blocks']
        required.update(str(path) + suffix for suffix in suffixes)
        allowed.update(str(path) + suffix for suffix in suffixes)
        if kind == 'grbl':
            allowed.update(str(path) + suffix for suffix in ['.resp', '.pos', '.timeout'])
    if kind == 'rs274':
        required.add('rs274-version.txt')
        allowed.add('rs274-version.txt')
    seen = set()
    total = 0
    destination = pathlib.Path(destination)
    if destination.is_symlink():
        raise ValueError('output directory is a link')
    with tarfile.open(fileobj=stream, mode='r|') as archive:
        for member in archive:
            path = pathlib.PurePosixPath(member.name)
            name = str(path)
            if (path.is_absolute() or '..' in path.parts or name not in allowed
                    or name in seen or not member.isfile()):
                raise ValueError('unexpected archive member')
            total += member.size
            if member.size > 256 * 1024**2 or total > 1024**3:
                raise ValueError('interpreter output exceeds size limit')
            target = destination / name
            for parent in reversed(target.parents):
                if parent.is_symlink():
                    raise ValueError('output parent is a link')
            target.parent.mkdir(parents=True, exist_ok=True)
            data = archive.extractfile(member)
            if data is None:
                raise ValueError('missing archive data')
            # Exclusive creation also refuses existing files and symlinks.
            with target.open('xb') as output:
                while chunk := data.read(65536):
                    output.write(chunk)
            seen.add(name)
    if kind == 'grbl':
        for program in programs:
            name = str(pathlib.PurePosixPath(program))
            if not {name + '.resp', name + '.timeout'} & seen:
                raise ValueError('missing validator response or timeout')
    if required - seen:
        raise ValueError('missing interpreter output')


if __name__ == '__main__':
    try:
        kind, listing, destination = sys.argv[1:]
        if kind not in ('rs274', 'grbl'):
            raise ValueError('unknown interpreter')
        # Match the shell lanes: only LF separates selected filenames.
        with pathlib.Path(listing).open(encoding='utf-8', newline='') as source:
            programs = source.read().split('\n')
        if programs and programs[-1] == '':
            programs.pop()
        extract(sys.stdin.buffer, kind, programs, destination)
    except (ValueError, OSError, tarfile.TarError) as error:
        print(f'interpreter output refused: {error}', file=sys.stderr)
        sys.exit(1)
