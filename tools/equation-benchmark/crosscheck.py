#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
# Copyright (c) 2026 Ahmed Faisal Alnasser
"""W1b: the benchmark's cross-check by other systems (docs/architecture/equation/w1-spec.md §4).

Each case is put to Giac/Xcas, SymPy, Maxima, PARI/GP and QEPCAD B, and polynomial systems also to Singular and msolve
(W2e, docs/architecture/equation/w2-spec.md decision 59), each run as a separate program through its public commands
only: no tool's code is copied, linked or inspected, and their answers are recorded as data. A tool is never the
referee. The case's own answer is derived by hand (for the W2e stress suite: the published solution count), and a
disagreement goes on the user's review list. Grades never depend on this file, and CI does not run it.

    python3 tools/equation-benchmark/crosscheck.py [--sympy-python PATH] [--only ID-PREFIX] [--tools a,b] [--embed]

--only runs the tools on the cases whose id starts with the prefix and keeps every other line of the file; --tools
runs only the named tools on them (their other lines are kept as they are); --embed runs no tool and only refreshes the
verdicts from crosscheck-verdicts.tsv. Singular and msolve report counts only. Singular gives the dimension, the
quotient's dimension (solutions with multiplicity) and the distinct real solutions (the Hermite form's signature);
msolve gives the distinct complex solutions (its parametrization's degree) and the real ones it isolates. The two
complex counts agree exactly when every solution is simple.

writes benchmarks/equation/crosscheck.jsonl, one line per case and tool:
{id, tool, version, input, output, seconds, status, verdict, note}. status is ok, timeout, error or not-attempted (the
problem is outside what the translation offers that tool). The verdict is read from
benchmarks/equation/crosscheck-verdicts.tsv (id, tool, the output's hash, verdict, note), written by a person reading
the output against the case's answer: agree, disagree, cannot (the tool did not solve it) or partial. A changed output
has no verdict until it is read again ("unread").
"""
import hashlib
import json
import os
import subprocess
import sys
import tempfile
import time
from fractions import Fraction

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
BENCH = os.path.join(ROOT, 'benchmarks', 'equation')
TIMEOUT = 60
TIMEOUTS = {'singular': 900, 'msolve': 900}  # the W2e stress suite's systems
TOOLS = ('giac', 'sympy', 'maxima', 'pari', 'qepcad', 'singular', 'msolve')
RELATIONS = {'Equal': '=', 'NotEqual': '!=', 'Less': '<', 'LessEqual': '<=', 'Greater': '>', 'GreaterEqual': '>='}
NAMES = {  # MathJSON function heads in each dialect
    'sympy': {'Sqrt': 'sqrt', 'Abs': 'Abs', 'Exp': 'exp', 'Ln': 'log', 'Sin': 'sin', 'Cos': 'cos', 'Tan': 'tan',
              'LambertW': 'LambertW', 'Floor': 'floor'},
    'giac': {'Sqrt': 'sqrt', 'Abs': 'abs', 'Exp': 'exp', 'Ln': 'ln', 'Sin': 'sin', 'Cos': 'cos', 'Tan': 'tan',
             'LambertW': 'LambertW', 'Floor': 'floor'},
    'maxima': {'Sqrt': 'sqrt', 'Abs': 'abs', 'Exp': 'exp', 'Ln': 'log', 'Sin': 'sin', 'Cos': 'cos', 'Tan': 'tan',
               'LambertW': 'lambert_w', 'Floor': 'floor'},
    'pari': {}, 'qepcad': {}, 'singular': {}, 'msolve': {},
}
CONSTANTS = {
    'sympy': {'Pi': 'pi', 'ExponentialE': 'E', 'ImaginaryUnit': 'I'},
    'giac': {'Pi': 'pi', 'ExponentialE': 'e', 'ImaginaryUnit': 'i'},
    'maxima': {'Pi': '%pi', 'ExponentialE': '%e', 'ImaginaryUnit': '%i'},
    'pari': {}, 'qepcad': {}, 'singular': {}, 'msolve': {},
}


class Untranslatable(Exception):
    """The expression uses something this tool's translation does not offer."""


def number(text, dialect):
    q = Fraction(text)
    if dialect == 'qepcad' and q.denominator != 1:
        raise Untranslatable('a non-integer coefficient')
    if q.denominator == 1:
        return f'Integer({q.numerator})' if dialect == 'sympy' else str(q.numerator)
    return f'Rational({q.numerator}, {q.denominator})' if dialect == 'sympy' else f'({q.numerator}/{q.denominator})'


def expr(j, d):
    """MathJSON in dialect d (sympy, giac, maxima, pari, qepcad); pari and qepcad take polynomials only."""
    if isinstance(j, dict) and 'num' in j:
        return number(j['num'], d)
    if isinstance(j, (int, float)):
        return number(str(j), d)
    if isinstance(j, str):
        if j in CONSTANTS[d]:
            return CONSTANTS[d][j]
        if j in ('Pi', 'ExponentialE', 'ImaginaryUnit'):
            raise Untranslatable(j)
        return j
    head, args = j[0], j[1:]
    poly_only = d in ('pari', 'qepcad')
    mul, pw = (' ', '^') if d == 'qepcad' else ('*', '**' if d == 'sympy' else '^')
    if head == 'Add':
        return '(' + ' + '.join(expr(a, d) for a in args) + ')'
    if head == 'Negate':
        return f'(-{expr(args[0], d)})' if d != 'qepcad' else f'(-1 {expr(args[0], d)})'
    if head == 'Multiply':
        return '(' + mul.join(expr(a, d) for a in args) + ')'
    if head == 'Power':
        if args[0] == 'ExponentialE' and not poly_only:
            return f"{NAMES[d]['Exp']}({expr(args[1], d)})"
        e = args[1]
        if poly_only and not (isinstance(e, dict) and 'num' in e and Fraction(e['num']).denominator == 1
                              and Fraction(e['num']) >= 0):
            raise Untranslatable('a power that is not a whole number')
        return f'({expr(args[0], d)}){pw}({expr(e, d)})' if d != 'qepcad' else f'{expr(args[0], d)}^{Fraction(e["num"]).numerator}'
    if poly_only:
        raise Untranslatable(head)
    if head == 'Divide':
        return f'(({expr(args[0], d)})/({expr(args[1], d)}))'
    if head == 'Log':
        ln = NAMES[d]['Ln']
        return f'({ln}({expr(args[0], d)})/{ln}({expr(args[1], d)}))' if len(args) == 2 else f'{ln}({expr(args[0], d)})'
    if head == 'Root':
        return f'(({expr(args[0], d)}){pw}(1/({expr(args[1], d)})))'
    if head in NAMES[d]:
        return f"{NAMES[d][head]}({', '.join(expr(a, d) for a in args)})"
    raise Untranslatable(head)


def polynomial(j):
    """MathJSON as an expanded polynomial over Q: {exponent tuple as sorted (name, power) pairs: Fraction}."""
    if isinstance(j, dict) and 'num' in j:
        return {(): Fraction(j['num'])}
    if isinstance(j, (int, float)):
        return {(): Fraction(str(j))}
    if isinstance(j, str):
        if j in ('Pi', 'ExponentialE', 'ImaginaryUnit'):
            raise Untranslatable(j)
        return {((j, 1),): Fraction(1)}
    head, args = j[0], j[1:]
    def add(a, b):
        out = dict(a)
        for k, c in b.items():
            out[k] = out.get(k, 0) + c
            if out[k] == 0:
                del out[k]
        return out
    def mul(a, b):
        out = {}
        for ka, ca in a.items():
            for kb, cb in b.items():
                e = dict(ka)
                for v, k in kb:
                    e[v] = e.get(v, 0) + k
                key = tuple(sorted(e.items()))
                out[key] = out.get(key, 0) + ca * cb
                if out[key] == 0:
                    del out[key]
        return out
    if head == 'Add':
        out = {}
        for a in args:
            out = add(out, polynomial(a))
        return out
    if head == 'Negate':
        return {k: -c for k, c in polynomial(args[0]).items()}
    if head == 'Multiply':
        out = {(): Fraction(1)}
        for a in args:
            out = mul(out, polynomial(a))
        return out
    if head == 'Power':
        e = args[1]
        if not (isinstance(e, dict) and 'num' in e and Fraction(e['num']).denominator == 1 and Fraction(e['num']) >= 0):
            raise Untranslatable('a power that is not a whole number')
        out, base = {(): Fraction(1)}, polynomial(args[0])
        for _ in range(Fraction(e['num']).numerator):
            out = mul(out, base)
        return out
    if head == 'Divide':
        d = polynomial(args[1])
        if list(d) != [()]:
            raise Untranslatable('a division by a non-constant')
        return {k: c / d[()] for k, c in polynomial(args[0]).items()}
    raise Untranslatable(head)


def polynomial_text(p):
    """An expanded polynomial as `21/5*x*y^2-1` (Singular's and msolve's input)."""
    parts = []
    for k, c in sorted(p.items(), key=lambda kc: (-sum(e for _, e in kc[0]), kc[0])):
        mono = '*'.join(v if e == 1 else f'{v}^{e}' for v, e in k)
        mag = abs(c)
        coef = str(mag.numerator) if mag.denominator == 1 else f'{mag.numerator}/{mag.denominator}'
        body = mono if mono and mag == 1 else f'{coef}*{mono}' if mono else coef
        parts.append(('-' if c < 0 else '+' if parts else '') + body)
    return ''.join(parts) or '0'


def relation(j, d):
    if not isinstance(j, list) or j[0] not in RELATIONS:
        raise Untranslatable(j[0] if isinstance(j, list) else 'a relation')
    lhs, rhs, sign = expr(j[1], d), expr(j[2], d), RELATIONS[j[0]]
    if d == 'sympy':
        return f'Eq({lhs}, {rhs})' if sign == '=' else f'Ne({lhs}, {rhs})' if sign == '!=' else f'({lhs}) {sign} ({rhs})'
    if d == 'maxima':
        return f'{lhs} = {rhs}' if sign == '=' else f'{lhs} {sign.replace("!=", "#")} {rhs}'
    if d == 'qepcad':
        return f'[ {lhs} {sign.replace("!=", "/=")} {rhs} ]'
    return f'{lhs} {sign.replace("=", "==") if sign == "=" and d == "pari" else sign} {rhs}'


def program(tool, case, request):
    """The tool's program for the case, or Untranslatable."""
    override = case.get('crosscheck', {}).get(tool)
    if override:
        return override
    if request is None:
        raise Untranslatable('the page refused the rows')
    rows = [r['json'] for r in request['rows']]
    targets, domain = request['targets'], request['domain']
    params = sorted({s for r in request['rows'] for s in r.get('symbols', [])} - set(targets))
    # rows that only constrain parameters (a > 0) are assumptions
    goal = [r for r in request['rows'] if set(r.get('symbols', [])) & set(targets)]
    assume = [r['json'] for r in request['rows'] if not set(r.get('symbols', [])) & set(targets)]
    if any(isinstance(r, list) and r[0] == 'ForAll' for r in rows):
        if tool != 'qepcad':
            raise Untranslatable('a quantifier')
        bound, body = rows[0][1], rows[0][2]
        free = [v for v in params + targets if v != bound]
        return f'[ case ]\n({",".join(free + [bound])})\n{len(free)}\n(A {bound}){relation(body, "qepcad")}.\nfinish\n'
    goal_json = [r['json'] for r in goal]
    if tool == 'sympy':
        dom = 'S.Reals' if domain == 'real' else 'S.Complexes'
        decl = [f"{v} = Symbol('{v}'{', real=True' if domain == 'real' else ''})" for v in targets]
        for p in params:
            positive = any(a == ['Greater', p, {'num': '0'}] for a in assume)
            decl.append(f"{p} = Symbol('{p}', {'positive' if positive else 'real'}=True)")
        if any(a not in [['Greater', p, {'num': '0'}] for p in params] for a in assume):
            raise Untranslatable('an assumption other than a parameter > 0')
        rels = [relation(r, 'sympy') for r in goal_json]
        call = (f'solveset({rels[0]}, {targets[0]}, {dom})' if len(rels) == 1 and len(targets) == 1
                else f'solve([{", ".join(rels)}], [{", ".join(targets)}], dict=True)')
        return 'from sympy import *\n' + '\n'.join(decl) + f'\nprint({call})\n'
    if tool == 'giac':
        pre = ''.join(f'assume({relation(a, "giac")});\n' for a in assume)
        fn = 'solve' if domain == 'real' else 'csolve'
        rels = [relation(r, 'giac') for r in goal_json]
        call = (f'{fn}({rels[0]},{targets[0]})' if len(rels) == 1 and len(targets) == 1
                else f'{fn}([{",".join(rels)}],[{",".join(targets)}])')
        return pre + call + ';\n'
    if tool == 'maxima':
        if assume or any(r[0] != 'Equal' for r in goal_json):
            raise Untranslatable('an inequality or an assumption')
        rels = [relation(r, 'maxima') for r in goal_json]
        arg = rels[0] if len(rels) == 1 else f'[{", ".join(rels)}]'
        var = targets[0] if len(targets) == 1 else f'[{", ".join(targets)}]'
        return f'display2d: false$\nlinel: 100000$\nload(to_poly_solve)$\nprint(to_poly_solve({arg}, {var}))$\n'
    if tool == 'pari':
        if len(goal_json) != 1 or goal_json[0][0] != 'Equal' or params or assume or len(targets) != 1:
            raise Untranslatable('not one polynomial equation in one unknown')
        p = f'({expr(goal_json[0][1], "pari")})-({expr(goal_json[0][2], "pari")})'
        v = targets[0]
        roots = 'polrootsreal(P)' if domain == 'real' else 'polroots(P)'
        return (f'P = subst({p}, {v}, x);\nprint(factor(P));\nprint({roots});\n'
                'F = factor(P)[,1]; for(i = 1, #F, if(poldegree(F[i]) > 2 && poldegree(F[i]) <= 11, print(polgalois(F[i]))));\n')
    if tool in ('singular', 'msolve'):
        if assume or params or any(r[0] != 'Equal' for r in goal_json):
            raise Untranslatable('not a system of polynomial equations without parameters')
        polys = [polynomial_text({k: c for k, c in polynomial(['Add', r[1], ['Negate', r[2]]]).items()}) for r in goal_json]
        if tool == 'msolve':
            return f"{','.join(targets)}\n0\n" + ',\n'.join(polys) + '\n'
        return (f"LIB \"rootsmr.lib\";\nring R = 0, ({','.join(targets)}), dp;\noption(redSB);\n"
                f"ideal I = {', '.join(polys)};\nideal G = std(I);\nprint(\"dim \" + string(dim(G)));\n"
                "if (dim(G) == 0) {\n  print(\"vdim \" + string(vdim(G)));\n"
                "  print(\"real \" + string(nrRootsDeterm(G)));\n}\nquit;\n")
    if tool == 'qepcad':
        if domain != 'real' or assume:
            raise Untranslatable('a complex domain or an assumption')
        if all(r[0] == 'Equal' for r in goal_json):
            raise Untranslatable('equations only: QEPCAD B would return the formula itself')
        free = params + targets
        body = ' /\\ '.join(relation(r, 'qepcad') for r in goal_json)
        return f'[ case ]\n({",".join(free)})\n{len(free)}\n[ {body} ].\nfinish\n'
    raise Untranslatable(tool)


def run(tool, prog, sympy_python):
    with tempfile.TemporaryDirectory() as tmp:
        path = os.path.join(tmp, 'case')
        with open(path, 'w', encoding='utf-8') as f:
            f.write(prog)
        cmd = {
            'sympy': [sympy_python, '-I', path],
            'giac': ['giac', path],
            'maxima': ['maxima', '--very-quiet', f'--batch={path}'],
            'pari': ['gp', '-q', '-f', '--default', 'colors=no', path],
            'qepcad': ['qepcad', '+N20000000'],
            'singular': ['Singular', '-q', path],
            'msolve': ['msolve', '-P', '1', '-f', path],
        }[tool]
        stdin = open(path, encoding='utf-8') if tool == 'qepcad' else subprocess.DEVNULL
        start = time.monotonic()
        try:
            p = subprocess.run(cmd, stdin=stdin, capture_output=True, text=True, timeout=TIMEOUTS.get(tool, TIMEOUT),
                               cwd=tmp)
            status = 'ok' if p.returncode == 0 else 'error'
            out = p.stdout + p.stderr
        except subprocess.TimeoutExpired:
            status, out = 'timeout', ''
        finally:
            if stdin is not subprocess.DEVNULL:
                stdin.close()
        return status, clean(tool, out), round(time.monotonic() - start, 3)


def clean(tool, out):
    lines = [l.rstrip() for l in out.splitlines()]
    if tool == 'giac':
        lines = [l for l in lines if l and not l.startswith('//') and 'Unable to open' not in l and not l.startswith('Added ')]
    if tool == 'maxima':
        lines = [l for l in lines if l.strip() and 'help system' not in l and 'CL-INFO' not in l
                 and not l.strip().startswith(('(Details', 'batch(', 'read and interpret', 'print(', 'display2d', 'linel', 'load(', '/tmp/', '"/tmp/'))
                 and not l.startswith('Warning: SIMPLE-WARNING')]
    if tool == 'msolve':
        return msolve_counts(out)
    if tool == 'singular':
        lines = [l for l in lines if l.split(' ')[0] in ('dim', 'vdim', 'real')] or lines[-3:]
    if tool == 'qepcad':
        if 'An equivalent quantifier-free formula:' in out:
            tail = out.split('An equivalent quantifier-free formula:', 1)[1]
            lines = [tail.split('=====')[0].strip()]
        else:
            lines = [l for l in lines if 'Error' in l][:3] or ['no formula']
    return '\n'.join(l for l in lines if l.strip()).strip()


def msolve_counts(out):
    """msolve's answer (-P 1) as counts: [-1] none, [1, n, -1, []] positive dimension, else the parametrization's degree
    (the distinct complex solutions) and the number of real points isolated."""
    import ast
    import re
    text = re.sub(r'-?\d+\s*/\s*\d+(?:\^-?\d+)?', '0', out.strip().rstrip(':'))  # fractions and dyadic bounds
    try:
        v = ast.literal_eval(text)
    except (ValueError, SyntaxError):
        return out.strip()[-300:]
    if v == [-1]:
        return 'dim -1\ncomplex 0\nreal 0'
    if v[0] != 0 or (v[1][0] == 1 and v[1][2] == -1):
        return 'dim positive'
    return f'dim 0\ncomplex {v[1][2]}\nreal {len(v[2][1])}'


def versions(sympy_python):
    def first(cmd, stdin=None):
        try:
            p = subprocess.run(cmd, input=stdin, capture_output=True, text=True, timeout=30)
            return (p.stdout + p.stderr).strip()
        except (OSError, subprocess.TimeoutExpired):
            return 'unavailable'
    package = lambda name: first(['dpkg-query', '-W', '-f', '${Version}', name])
    return {
        'sympy': 'SymPy ' + first([sympy_python, '-I', '-c', 'import sympy; print(sympy.__version__)']),
        'giac': 'Giac/Xcas ' + package('xcas'),
        'maxima': 'Maxima ' + package('maxima'),
        'pari': 'PARI/GP ' + package('pari-gp'),
        'qepcad': 'QEPCAD B ' + package('qepcad'),
        'singular': 'Singular ' + package('singular'),
        'msolve': 'msolve ' + package('msolve'),
    }


def main():
    sympy_python = sys.argv[sys.argv.index('--sympy-python') + 1] if '--sympy-python' in sys.argv else sys.executable
    cases = [json.loads(l) for l in open(os.path.join(BENCH, 'cases.jsonl'), encoding='utf-8') if l.strip()]
    requests = {}
    for l in open(os.path.join(BENCH, 'requests.jsonl'), encoding='utf-8'):
        if l.strip():
            j = json.loads(l)
            requests[j['id']] = j.get('request')
    verdicts = {}
    path = os.path.join(BENCH, 'crosscheck-verdicts.tsv')
    if os.path.exists(path):
        for l in open(path, encoding='utf-8'):
            f = l.rstrip('\n').split('\t')
            if len(f) >= 4 and not l.startswith('#'):
                verdicts[(f[0], f[1], f[2])] = (f[3], f[4] if len(f) > 4 else '')
    path_out = os.path.join(BENCH, 'crosscheck.jsonl')
    old = [json.loads(l) for l in open(path_out, encoding='utf-8')] if os.path.exists(path_out) else []
    if '--embed' in sys.argv:
        for o in old:
            if o.get('hash'):
                o['verdict'], o['note'] = verdicts.get((o['id'], o['tool'], o['hash']), ('unread', ''))
        with open(path_out, 'w', encoding='utf-8') as f:
            for o in old:
                f.write(json.dumps(o, ensure_ascii=False) + '\n')
        return
    only = sys.argv[sys.argv.index('--only') + 1] if '--only' in sys.argv else None
    tools = tuple(sys.argv[sys.argv.index('--tools') + 1].split(',')) if '--tools' in sys.argv else TOOLS
    ids = {c['id'] for c in cases}
    tool_versions = versions(sympy_python)
    selected = lambda o: (not only or o['id'].startswith(only)) and o['tool'] in tools
    out = [o for o in old if (only or '--tools' in sys.argv) and not selected(o) and o['id'] in ids]
    for case in (c for c in cases if not only or c['id'].startswith(only)):
        for tool in tools:
            try:
                prog = program(tool, case, requests.get(case['id']))
            except Untranslatable as e:
                out.append({'id': case['id'], 'tool': tool, 'version': tool_versions.get(tool, ''), 'input': '',
                            'output': '', 'seconds': 0, 'status': 'not-attempted', 'verdict': '', 'note': str(e)})
                continue
            status, text, seconds = run(tool, prog, sympy_python)
            digest = hashlib.sha256(text.encode()).hexdigest()[:12]
            verdict, note = verdicts.get((case['id'], tool, digest), ('unread', ''))
            out.append({'id': case['id'], 'tool': tool, 'version': tool_versions.get(tool, ''), 'input': prog,
                        'output': text, 'hash': digest, 'seconds': seconds, 'status': status, 'verdict': verdict,
                        'note': note})
            print(f"{case['id']:18} {tool:7} {status:8} {seconds:7.3f}s  {text[:90]!r}", flush=True)
    order = {c['id']: i for i, c in enumerate(cases)}
    out.sort(key=lambda o: (order.get(o['id'], 1 << 30), TOOLS.index(o['tool'])))
    with open(path_out, 'w', encoding='utf-8') as f:
        for o in out:
            f.write(json.dumps(o, ensure_ascii=False) + '\n')


if __name__ == '__main__':
    main()
