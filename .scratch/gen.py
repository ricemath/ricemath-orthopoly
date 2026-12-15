import re
doc = open('docs/perl.md').read().split('\n')
start = next(i for i, l in enumerate(doc) if l.startswith('### `legendre_p`'))
end = next(i for i, l in enumerate(doc) if l.startswith('## Errors'))
secs = []
cur = None
for l in doc[start:end]:
    m = re.match(r'### `(\w+)`', l)
    if m:
        cur = [m.group(1), []]
        secs.append(cur)
    elif cur:
        cur[1].append(l)


def clean(s):
    s = re.sub(r'\[([^\]]*)\]\(#[^)]*\)', r'\1', s)
    s = re.sub(r'\[([^\]]*)\]\(([^)]*)\)', r'\1 (\2)', s)
    s = s.replace('**', '')
    s = re.sub(r'`([^`]*)`', lambda m: 'C<< %s >>' % m.group(1), s)
    return s


out = []
for name, lines in secs:
    out.append('=head2 %s\n' % name)
    fence = None
    tbl = []

    def flush():
        if tbl:
            out.append('=over 4\n')
            for r in tbl:
                c = [x.strip() for x in r.strip().strip('|').split('|')]
                out.append('=item C<< %s >>\n' % c[0].strip('`'))
                out.append(clean('Type: %s. Meaning: %s Limits: %s' % (c[1], c[3], c[4])) + '\n')
            out.append('=back\n')
            del tbl[:]

    for l in lines:
        if l.startswith('```'):
            if fence is None:
                fence = l[3:].strip()
                if fence == 'text':
                    out.append('Output:\n')
            else:
                fence = None
                out.append('')
            continue
        if fence is not None:
            out.append('    ' + l if l else '')
            continue
        if l.startswith('|'):
            if l.startswith('| Name') or l.startswith('| ---'):
                continue
            tbl.append(l)
            continue
        flush()
        if not l.strip():
            continue
        l = l.strip()
        if l.startswith('- **Method'):
            continue
        l = re.sub(r'^- \*\*([^*]+):\*\* ?', r'\1: ', l)
        if l.startswith('- '):
            out.append('Case: ' + clean(l[2:]) + '\n')
            continue
        out.append(clean(l) + '\n')
    flush()
    out.append('=head2 %s_f32\n' % name)
    out.append('The single precision twin of C<< %s >>. It takes the same arguments and has the limits of single precision.\n' % name)
open('.scratch/funcs.pod', 'w').write('\n'.join(out))
