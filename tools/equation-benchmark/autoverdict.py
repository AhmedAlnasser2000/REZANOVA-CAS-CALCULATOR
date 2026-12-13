#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
# Copyright (c) 2026 Ahmed Faisal Alnasser
"""W1b: automatic help with the cross-check verdicts (docs/architecture/equation/w1-spec.md §4).

Run with a Python that has SymPy (it parses the tools' text; it decides nothing about the equations):

    PYTHON tools/equation-benchmark/autoverdict.py

For every cross-check output in benchmarks/equation/crosscheck.jsonl without a verdict in crosscheck-verdicts.tsv:
- an output that is not an answer (a timeout, an error, an unevaluated call, a ConditionSet, "Unable to solve") is
  marked "cannot";
- a finite answer is compared numerically with the values of the case's own expected answer (derived by hand): the same
  values "agree", missing values "partial", extra values "disagree" (extra non-real values on a real problem: "partial");
- anything else stays unread, for a person.
Every verdict written here carries the note prefix "auto:", so it is never mistaken for a reading; a person reads every
"disagree" before the review.
"""
import hashlib
import json
import os
import re
import signal
import sys

from sympy import E, I, LambertW, N, cos, exp, log, pi, real_root, sin, sqrt, tan, atan, asin
from sympy.parsing.sympy_parser import (convert_xor, implicit_multiplication_application, parse_expr,
                                        standard_transformations)

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
BENCH = os.path.join(ROOT, 'benchmarks', 'equation')
T = standard_transformations + (implicit_multiplication_application, convert_xor)
NAMES = {'sqrt': sqrt, 'cbrt': lambda x: real_root(x, 3),  # ∛ on the page is the real cube root
         'exp': exp, 'log': log, 'ln': log, 'pi': pi, 'E': E, 'I': I, 'LambertW': LambertW,
         'cos': cos, 'sin': sin, 'tan': tan, 'atan': atan, 'arctan': atan, 'arcsin': asin, 'asin': asin}
NOT_ANSWERS = ('ConditionSet', 'Unable to solve', 'Unable to isolate', '%solve(', 'Error', 'no formula', 'not a polynomial')


def value(text):
    """A number from a piece of maths text (page notation or a tool's), or None."""
    t = text.strip()
    t = t.replace('−', '-').replace('·', '*').replace('π', 'pi').replace('%pi', 'pi').replace('%i', 'I').replace('%e', 'E')
    t = re.sub(r'W₀\(', 'LambertW(', t)
    t = re.sub(r'(\d)√', r'\1*√', t)
    t = re.sub(r'⁵√(\d+)', r'(\1)**(1/5)', t)
    t = re.sub(r'∛\(', 'cbrt(', t)
    t = re.sub(r'∛(\d+|[A-Za-z])', r'cbrt(\1)', t)
    t = re.sub(r'√\(', 'sqrt(', t)
    t = re.sub(r'√(\d+|[A-Za-z])', r'sqrt(\1)', t)
    t = re.sub(r'\be\^\(', 'exp(', t)
    t = re.sub(r'\be\^(\w+)', r'exp(\1)', t)
    t = re.sub(r'(?<![A-Za-z])i(?![A-Za-z])', '*I', t).replace('(*I', '(I').replace(' *I', ' I')
    t = t.replace('**I', '*I').lstrip('*')
    try:
        v = complex(N(parse_expr(t, local_dict=NAMES, transformations=T), 30))
    except Exception:
        return None
    return v


def expected_values(case):
    """The finite answer's values (complex numbers, coordinates flattened per point), or None."""
    text = case.get('expected') or ''
    if not text or any(s in text for s in ('∈', 'If ', 'k ∈', 'Otherwise', 'No solution', 'True', '<', '>', '≤', '≥', '≠')):
        return None
    points = []
    for line in text.split('\n'):
        if not line.strip() or line.startswith('  '):
            continue
        rhs = line.split('=', 1)[1] if '=' in line else line.split('≈', 1)[1] if '≈' in line else None
        if rhs is None:
            return None
        rhs = rhs.strip()
        coords = rhs[1:-1].split(', ') if rhs.startswith('(') and ', ' in rhs and line.lstrip().startswith('(') else [rhs]
        vs = [value(c) for c in coords]
        if any(v is None for v in vs):
            return None
        points.append(tuple(vs))
    return points


def tool_values(tool, output):
    """The values in a tool's finite answer, or None when they cannot be read."""
    o = output.strip()
    try:
        if tool == 'pari':
            lines = [l for l in o.splitlines() if l.endswith(']~')]
            return [(value(v.replace(' E', 'e')),) for v in lines[0][1:-2].split(', ')] if lines else None
        if tool == 'giac':
            m = re.match(r'^list\[(.*)\]$', o.splitlines()[0])
            if not m or 'x>' in o or 'and' in o:
                return None
            items = re.split(r',(?![^\[\(]*[\]\)])', m.group(1))
            return [(value(i.replace('LambertW(-1/exp(2),-1)', 'LambertW(-1/exp(2), -1)')),) for i in items] if items != [''] else []
        if tool == 'maxima':
            if not o.startswith('%union(') or '%if' in o or '%z' in o or '%c' in o:
                return None
            pts = re.findall(r'\[([^\[\]]*)\]', o)
            return [tuple(value(p.split('=', 1)[1]) for p in pt.split(',') if '=' in p) for pt in pts]
        if tool == 'sympy':
            if o == 'EmptySet':
                return []
            if o.startswith('{') and o.endswith('}') and 'Lambda' not in o:
                return [(value(v),) for v in re.split(r',(?![^\(]*\))', o[1:-1])]
            if o.startswith('[{'):
                pts = re.findall(r'\{([^{}]*)\}', o)
                return [tuple(value(kv.split(':', 1)[1]) for kv in pt.split(', ')) for pt in pts]
    except Exception:
        return None
    return None


def close(a, b):
    return len(a) == len(b) and all(x is not None and y is not None and abs(x - y) <= 1e-6 * max(1, abs(y)) for x, y in zip(a, b))


class Slow(Exception):
    pass


def _alarm(*_):
    raise Slow()


def judge(case, tool, output, status):
    if status in ('timeout', 'error') or not output or any(s in output for s in NOT_ANSWERS):
        return 'cannot', 'auto: not an answer'
    if len(output) > 1500:
        return None  # too long to compare automatically: left for a person
    signal.signal(signal.SIGALRM, _alarm)
    signal.alarm(5)
    try:
        return _compare(case, tool, output)
    except Slow:
        return None
    finally:
        signal.alarm(0)


def _compare(case, tool, output):
    ref = expected_values(case)
    got = tool_values(tool, output)
    if ref is None or got is None or any(None in p for p in got):
        return None
    missing = [r for r in ref if not any(close(g, r) for g in got)]
    extra = [g for g in got if not any(close(g, r) for r in ref)]
    if not missing and not extra:
        return 'agree', 'auto: the same values numerically'
    if extra and case['domain'] == 'real' and all(any(abs(c.imag) > 1e-9 for c in g) for g in extra) and not missing:
        return 'partial', 'auto: the same real values, plus non-real ones'
    if extra:
        return 'disagree', f'auto: values not in the answer: {extra[:3]}'
    return 'partial', f'auto: {len(missing)} value(s) missing'


def main():
    cases = {json.loads(l)['id']: json.loads(l) for l in open(os.path.join(BENCH, 'cases.jsonl'), encoding='utf-8') if l.strip()}
    path = os.path.join(BENCH, 'crosscheck-verdicts.tsv')
    lines = open(path, encoding='utf-8').read().splitlines() if os.path.exists(path) else ['# id\ttool\toutput hash\tverdict\tnote']
    known = {tuple(l.split('\t')[:3]) for l in lines if not l.startswith('#')}
    added = {}
    for l in open(os.path.join(BENCH, 'crosscheck.jsonl'), encoding='utf-8'):
        j = json.loads(l)
        if j['status'] == 'not-attempted' or (j['id'], j['tool'], j['hash']) in known or j['id'] not in cases:
            continue
        v = judge(cases[j['id']], j['tool'], j['output'], j['status'])
        if v:
            lines.append('\t'.join([j['id'], j['tool'], j['hash'], v[0], v[1]]))
            added[v[0]] = added.get(v[0], 0) + 1
    open(path, 'w', encoding='utf-8').write('\n'.join(lines) + '\n')
    print('auto verdicts added:', added)


if __name__ == '__main__':
    main()
