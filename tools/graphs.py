"""The test graphs `typical` and `stress` (QUALITY-PERFORMANCE-GRAPH-01), made up, as pw-dump
writes them, with no private data (P-6). Run from the repository's root:
python3 -I tools/graphs.py → tests/graphs/typical.json, tests/graphs/stress.json"""
import json, os, random

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'tests', 'graphs')

FRONT = ['FL', 'FR']


class Graph:
    def __init__(self, seed):
        self.r = random.Random(seed)
        self.objs, self.next = [], 30
        self.clients = {}

    def id(self):
        self.next += 1
        return self.next

    def client(self, app):
        if app not in self.clients:
            i = self.id()
            self.objs.append({'id': i, 'type': 'PipeWire:Interface:Client',
                              'info': {'props': {'application.name': app, 'application.process.binary': app.lower().replace(' ', '-')}}})
            self.clients[app] = i
        return self.clients[app]

    def device(self, desc):
        i = self.id()
        self.objs.append({'id': i, 'type': 'PipeWire:Interface:Device',
                          'info': {'props': {'device.description': desc, 'media.class': 'Audio/Device'}}})
        return i

    def node(self, name, desc, cls, ins=(), outs=(), app=None, device=None, factory=None, group=None,
             driver=False, state='suspended', error=None, media_name=None, fmt='32 bit float mono audio'):
        i = self.id()
        props = {'node.name': name, 'node.description': desc, 'media.class': cls,
                 'client.id': self.client(app or 'WirePlumber')}
        if media_name: props['media.name'] = media_name
        if device: props['device.id'] = device
        if factory: props['factory.name'] = factory
        if group: props['node.link-group'] = group
        if driver: props['node.driver'] = True
        info = {'state': state, 'props': props}
        if error: info['error'], info['state'] = error, 'error'
        n = {'id': i, 'type': 'PipeWire:Interface:Node', 'info': info, 'in': [], 'out': []}
        self.objs.append(n)
        for d, names in (('input', ins), ('output', outs)):
            for k, pn in enumerate(names):
                pi = self.id()
                ch = pn.rsplit('_', 1)[-1]
                media = ({'mediaType': 'application', 'mediaSubtype': 'control'} if 'midi' in fmt else
                         {'mediaType': 'video', 'mediaSubtype': 'raw'} if fmt == 'video' else
                         {'mediaType': 'audio', 'mediaSubtype': 'dsp'})
                self.objs.append({'id': pi, 'type': 'PipeWire:Interface:Port',
                                  'info': {'direction': d, 'props': {'port.name': pn, 'port.id': k, 'node.id': i,
                                           'audio.channel': ch, 'format.dsp': fmt,
                                           'port.monitor': pn.startswith('monitor_')},
                                           'params': {'EnumFormat': [media]}}})
                n['in' if d == 'input' else 'out'].append(pi)
        return n

    def link(self, a, ap, b, bp, state='active', passive=False):
        i = self.id()
        self.objs.append({'id': i, 'type': 'PipeWire:Interface:Link',
                          'info': {'output-node-id': a['id'], 'output-port-id': a['out'][ap],
                                   'input-node-id': b['id'], 'input-port-id': b['in'][bp], 'state': state},
                          'props': {'link.passive': passive}})

    def pair(self, a, b, state='active', passive=False):
        """a's outputs to b's inputs, one to one, as many as both have"""
        for k in range(min(len(a['out']), len(b['in']))):
            self.link(a, k, b, k, state, passive)

    def drive(self, driver, nodes):
        for n in [driver] + nodes:
            n['info']['props']['node.driver-id'] = driver['id']
            if n['info']['state'] != 'error':
                n['info']['state'] = 'running'

    def dump(self, path):
        out = [{k: v for k, v in o.items() if k not in ('in', 'out')} for o in self.objs]
        json.dump(out, open(os.path.join(OUT, path), 'w'), indent=1)
        count = lambda t: sum(1 for o in self.objs if o['type'].endswith(t))
        print(path, 'nodes', count('Node'), 'ports', count('Port'), 'links', count('Link'))


def chans(n):
    return {1: ['MONO'], 2: FRONT, 6: ['FL', 'FR', 'FC', 'LFE', 'RL', 'RR'],
            8: ['FL', 'FR', 'FC', 'LFE', 'RL', 'RR', 'SL', 'SR']}.get(n) or [f'AUX{k}' for k in range(n)]


APPS = ['Firefox', 'Music Player', 'Video Call', 'Game', 'Synth', 'Recorder', 'Browser Tab', 'Podcast',
        'Notifier', 'Editor', 'Mixer Tool', 'Radio', 'Sampler', 'Voice Chat', 'Tuner', 'Drum Machine']


def build(g, cards, streams, extra_inputs, chains, nulls, fanout, widths):
    r = g.r
    sinks, sources = [], []
    for c in range(cards):
        dev = g.device(f'Sound Card {c + 1}')
        n = widths[c % len(widths)]
        cs = chans(n)
        sinks.append(g.node(f'alsa_output.card{c}', f'Sound Card {c + 1} Output', 'Audio/Sink',
                            ins=[f'playback_{x}' for x in cs], outs=[f'monitor_{x}' for x in cs],
                            device=dev, factory='api.alsa.pcm.sink', driver=True))
        sources.append(g.node(f'alsa_input.card{c}', f'Sound Card {c + 1} Input', 'Audio/Source',
                              outs=[f'capture_{x}' for x in cs[:max(2, n // 2)]],
                              device=dev, factory='api.alsa.pcm.source', driver=True))
    progs = []
    for s in range(streams):
        app = APPS[s % len(APPS)] + ('' if s < len(APPS) else f' {s // len(APPS) + 1}')
        progs.append(g.node(f'{app.lower().replace(" ", "_")}.out', app, 'Stream/Output/Audio',
                            outs=[f'output_{x}' for x in FRONT], app=app, media_name=f'{app} — playback {s}'))
    recs = []
    for s in range(extra_inputs):
        app = APPS[(s * 3) % len(APPS)]
        recs.append(g.node(f'{app.lower().replace(" ", "_")}.in{s}', app, 'Stream/Input/Audio',
                           ins=[f'input_{x}' for x in FRONT], app=app, media_name=f'{app} — capture {s}'))
    virt = [g.node(f'null_sink_{k}', f'Virtual Sink {k + 1}', 'Audio/Sink', ins=[f'playback_{x}' for x in FRONT],
                   outs=[f'monitor_{x}' for x in FRONT], factory='support.null-audio-sink', driver=True) for k in range(nulls)]
    groups = []
    for k in range(chains):
        grp = f'filter-chain-{k}'
        a = g.node(f'effect_input.eq{k}', f'Equalizer {k + 1}', 'Audio/Sink', ins=[f'playback_{x}' for x in FRONT],
                   outs=[f'monitor_{x}' for x in FRONT], app='Effects', group=grp)  # a sink's monitor, as every real one
        b = g.node(f'effect_output.eq{k}', f'Equalizer {k + 1} Out', 'Stream/Output/Audio',
                   outs=[f'output_{x}' for x in FRONT], app='Effects', group=grp)
        groups.append((a, b))
    return sinks, sources, progs, recs, virt, groups


def wire(g, sinks, sources, progs, recs, virt, groups, fanout, skip=5):
    r = g.r
    live = {}  # driver id → nodes it drives
    targets = sinks[:2] + [a for a, _ in groups]
    for k, p in enumerate(progs):
        if k % skip == skip - 1:
            continue  # some programs not linked: the third area
        t = targets[k % len(targets)]
        g.pair(p, t, passive=(k % 7 == 3))
        for _ in range(fanout if k % 3 == 0 else 0):
            g.pair(p, r.choice(virt + sinks))
    for k, (a, b) in enumerate(groups):
        g.pair(b, sinks[k % len(sinks)])
    for k, rec in enumerate(recs):
        if k % 4 == 3:
            continue
        src = sources[k % len(sources)]
        for j in range(min(len(src['out']), 2)):
            g.link(src, j, rec, j)
    for k, v in enumerate(virt):
        if k % 2 == 0 and recs:
            g.pair(v, recs[k % len(recs)], state='paused')
    # under a driver: all that links join to it, as PipeWire runs them together
    for d in drivers_of(sinks, sources):
        g.drive(d, [n for n in reach(g, d) if n is not d])


def drivers_of(sinks, sources):
    return [sinks[0], sources[0]] + ([sinks[3], sources[5]] if len(sinks) > 5 else [])


def reach(g, start):
    nodes = {o['id']: o for o in g.objs if o['type'].endswith('Node')}
    links = [(o['info']['output-node-id'], o['info']['input-node-id']) for o in g.objs if o['type'].endswith('Link')]
    for grp in {n['info']['props'].get('node.link-group') for n in nodes.values()} - {None}:
        members = [i for i, n in nodes.items() if n['info']['props'].get('node.link-group') == grp]
        links += list(zip(members, members[1:]))
    seen, todo = {start['id']}, [start['id']]
    while todo:
        v = todo.pop()
        for a, b in links:
            for x, y in ((a, b), (b, a)):
                if x == v and y not in seen and 'node.driver-id' not in nodes[y]['info']['props']:
                    seen.add(y); todo.append(y)
    return [nodes[i] for i in seen]


def typical():
    g = Graph(1)
    parts = build(g, cards=3, streams=34, extra_inputs=8, chains=3, nulls=2, fanout=0, widths=[2, 2, 8])
    sinks, sources, progs, recs, virt, groups = parts
    g.node('Dummy-Driver', 'Dummy-Driver', None, factory='support.node.driver', driver=True)
    g.node('midi-bridge', 'Midi-Bridge', 'Midi/Bridge', ins=['Synth:in_1'], outs=['Keys:out_1'],
           factory='api.alsa.seq.bridge', fmt='8 bit raw midi')
    g.node('v4l2_input.camera', 'Camera', 'Video/Source', outs=['out_0'], factory='api.v4l2.source', fmt='video')
    g.node('broken.out', 'Broken Player', 'Stream/Output/Audio', outs=['output_FL', 'output_FR'], app='Broken Player',
           error='no matching format: S32LE at 192000 Hz')
    wire(g, *parts, fanout=0, skip=3)
    g.dump('typical.json')


def stress():
    g = Graph(2)
    parts = build(g, cards=20, streams=170, extra_inputs=29, chains=20, nulls=20, fanout=6, widths=[16, 32, 8, 16, 24])
    wire(g, *parts, fanout=6, skip=6)
    g.node('broken.out', 'Broken Player', 'Stream/Output/Audio', outs=['output_FL', 'output_FR'], app='Broken Player',
           error='no matching format: S32LE at 192000 Hz')
    g.dump('stress.json')


typical()
stress()
