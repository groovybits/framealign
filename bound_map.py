# SPDX-License-Identifier: LGPL-2.1-or-later
"""Create and verify a content-bound file-matcher report."""
import argparse
import hashlib
import json
import shutil
import subprocess
import tempfile
from pathlib import Path


def digest(path):
    h = hashlib.sha256()
    with open(path, 'rb') as stream:
        while chunk := stream.read(1024 * 1024):
            h.update(chunk)
    return h.hexdigest()


def identity_path(report):
    return Path(str(report) + '.identity.json')


def identities(report, reference, candidate):
    return dict(version=1, report=digest(report), reference=digest(reference),
                candidate=digest(candidate))


def verify(report, reference, candidate):
    with identity_path(report).open(encoding='utf-8') as f:
        binding = json.load(f)
    if binding != identities(report, reference, candidate):
        raise ValueError('Report or input identity does not match the map binding')
    return binding


def create(report, reference, candidate, framealign='framealign'):
    report = Path(report)
    binding_path = identity_path(report)
    if report.exists() or binding_path.exists():
        raise FileExistsError('Report or identity file already exists')
    before = [digest(reference), digest(candidate)]
    with tempfile.TemporaryDirectory(prefix='framealign-map-') as tmp:
        staged = Path(tmp) / 'report.json'
        subprocess.run([str(framealign), '-o', str(staged), str(reference), str(candidate)], check=True)
        binding = identities(staged, reference, candidate)
        if before != [binding['reference'], binding['candidate']]:
            raise ValueError('Input changed while creating the map')
        with report.open('xb') as target, staged.open('rb') as source:
            shutil.copyfileobj(source, target, 1024 * 1024)
        with binding_path.open('x', encoding='utf-8') as target:
            json.dump(binding, target, separators=(',', ':'))
            target.write('\n')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('report')
    parser.add_argument('reference')
    parser.add_argument('candidate')
    parser.add_argument('--framealign', default='framealign')
    args = parser.parse_args()
    create(args.report, args.reference, args.candidate, args.framealign)


if __name__ == '__main__':
    main()
