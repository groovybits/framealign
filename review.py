"""Run generated alignment cases with both experimental passes enabled."""

from pathlib import Path
import json
import sys
import tempfile

import holdout


def main():
    binary = Path(sys.argv[1]).resolve(strict=True)
    command = [binary, *holdout.EXTRA, *holdout.COMMON]
    expected = json.loads(Path(__file__).with_name('holdout-results.json').read_text())
    same = holdout.sha(binary.read_bytes()) == expected['sha256']['candidate']
    same &= holdout.execute(['ffmpeg', '-version']).decode().splitlines()[0] == expected['ffmpeg']
    with tempfile.TemporaryDirectory() as tmp:
        rows = list(holdout.measure(Path(tmp), {'candidate': command}))
    # Wrong-pair samples are tuples in memory and arrays in the JSON file.
    rows = json.loads(json.dumps(rows))
    if same:
        baseline = {(r['case'], r['crf']): r['candidate'] for r in expected['rows']}
        if len(rows) != len(baseline) or any(r['candidate'] != baseline[r['case'], r['crf']] for r in rows):
            raise SystemExit('Results differ from the saved run. Check the decoder and test settings.')
        print('The generated maps agree with the recorded counts and wrong-pair samples.')
    total = sum(r['eligible'] for r in rows)
    print('Eligible pairs per direction', total)
    for key in ['forward', 'reverse']:
        print(key, {k:sum(r['candidate'][key][k] for r in rows)
                    for k in ['correct', 'missed', 'wrong']})
    print('Asymmetric pairs', sum(r['candidate']['asymmetric'] for r in rows))
    print('A wrong pair is a false alignment, even if both directions agree.')


if __name__ == '__main__':
    main()
