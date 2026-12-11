"""The showcase graph: made up, as pw-dump writes it, with no private data (P-6), for the README's
screenshots. Every object has an id of its own, written here: a node added later takes new ids,
so the others keep theirs and a screenshot taken again shows the same numbers. Each case is one
seen in the graph base. Run from the repository's root:
python3 -I tools/showcase.py → tests/graphs/showcase.json"""
import json, os

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'tests', 'graphs', 'showcase.json')
objs = []

AUDIO = {'mediaType': 'audio', 'mediaSubtype': 'dsp'}
MIDI = {'mediaType': 'application', 'mediaSubtype': 'control'}
VIDEO = {'mediaType': 'video', 'mediaSubtype': 'raw'}


def serial(i):
    """`object.serial`: PipeWire counts it up for every object it ever made; here, past the id."""
    return 4000 + i


def client(i, app, **props):
    objs.append({'id': i, 'type': 'PipeWire:Interface:Client', 'version': 3,
                 'info': {'props': {'application.name': app, 'object.id': i, 'object.serial': serial(i), **props}}})


def device(i, name, desc, api='alsa', cls='Audio/Device', profiles=(), profile=None, routes=(), chosen=()):
    """A device; an audio one with the profiles it offers (index, name, description), the one it
    has, the ports it offers (index, name, description, direction, available, its places on the
    device, the profiles they are in) and the ports its nodes have (Devices, UI-ENGINE-DEVICES)."""
    info = {'props': {'device.name': name, 'device.description': desc, 'device.api': api,
                      'media.class': cls, 'object.id': i, 'object.serial': serial(i)}}
    if profiles:
        enum = [{'index': k, 'name': n, 'description': d, 'available': 'yes'} for k, n, d in profiles]
        routes_all = [{'index': k, 'name': n, 'description': d, 'direction': way, 'available': avail,
                       'devices': list(places), 'profiles': list(in_profiles)}
                      for k, n, d, way, avail, places, in_profiles in routes]
        info['params'] = {
            'EnumProfile': enum,
            'Profile': [{**p, 'save': False} for p in enum if p['index'] == profile],
            'EnumRoute': routes_all,
            'Route': [{**{k: v for k, v in r_.items() if k not in ('devices', 'profiles')}, 'device': place, 'save': False}
                      for r_ in routes_all for k_, place in chosen if r_['index'] == k_],
        }
    objs.append({'id': i, 'type': 'PipeWire:Interface:Device', 'version': 3, 'info': info})


def node(i, props, ins=(), outs=(), state='running', media=AUDIO):
    """A node and its ports, numbered from i + 1: inputs first, then outputs. A port given as
    (name, media) carries that media, as a JACK client's MIDI port beside its audio ones."""
    props = {**props, 'object.id': i, 'object.serial': serial(i), 'node.loop.name': 'data-loop.0'}
    count = lambda names: sum(1 for _ in names)
    objs.append({'id': i, 'type': 'PipeWire:Interface:Node', 'version': 3,
                 'info': {'max-input-ports': 65 if ins else 0, 'max-output-ports': 65 if outs else 0,
                          'change-mask': ['input-ports', 'output-ports', 'state', 'props', 'params'],
                          'n-input-ports': count(ins), 'n-output-ports': count(outs),
                          'state': state, 'error': None, 'props': props,
                          'params': {'EnumFormat': [media], 'Props': [{'volume': 1.0, 'mute': False}]}}})
    k = i
    for direction, names in (('input', ins), ('output', outs)):
        for n, name in enumerate(names):
            k += 1
            name, carried = name if isinstance(name, tuple) else (name, media)
            objs.append({'id': k, 'type': 'PipeWire:Interface:Port', 'version': 3,
                         'info': {'direction': direction,
                                  'props': {'port.name': name, 'port.id': n, 'node.id': i,
                                            'object.id': k, 'object.serial': serial(k),
                                            'audio.channel': name.rsplit('_', 1)[-1],
                                            'port.monitor': name.startswith('monitor_')},
                                  'params': {'EnumFormat': [carried]}}})


def link(i, out_node, out_port, in_node, in_port, state='active', passive=False):
    objs.append({'id': i, 'type': 'PipeWire:Interface:Link', 'version': 3,
                 'info': {'output-node-id': out_node, 'output-port-id': out_port,
                          'input-node-id': in_node, 'input-port-id': in_port, 'state': state,
                          'props': {'link.output.node': out_node, 'link.output.port': out_port,
                                    'link.input.node': in_node, 'link.input.port': in_port,
                                    'link.passive': passive, 'object.id': i, 'object.serial': serial(i)}}})


objs.append({'id': 0, 'type': 'PipeWire:Interface:Core', 'version': 4,
             'info': {'name': 'pipewire-0', 'version': '1.6.9',
                      'props': {'core.name': 'pipewire-0', 'object.id': 0, 'object.serial': 0}}})

# clients: PipeWire's own and WirePlumber, the system; then the programs
client(30, 'pipewire', **{'application.process.binary': 'pipewire'})
client(31, 'WirePlumber', **{'application.process.binary': 'wireplumber', 'wireplumber.daemon': True})
client(32, 'Firefox', **{'application.process.binary': 'firefox'})
client(33, 'Spotify', **{'application.process.binary': 'spotify'})
client(34, 'OBS Studio', **{'application.process.binary': 'obs'})
client(35, 'Bitwig Studio', **{'application.process.binary': 'bitwig-studio'})
client(36, 'easyeffects', **{'application.process.binary': 'easyeffects'})
client(37, 'mpv', **{'application.process.binary': 'mpv'})
client(38, 'Discord', **{'application.process.binary': 'discord'})

device(20, 'alsa_card.usb-Focusrite_Scarlett_2i2', 'Scarlett 2i2 USB',
       profiles=[(0, 'off', 'Off'), (1, 'output:analog-stereo+input:analog-stereo', 'Analog Stereo Duplex'),
                 (2, 'output:analog-stereo', 'Analog Stereo Output'), (3, 'input:analog-stereo', 'Analog Stereo Input'),
                 (4, 'pro-audio', 'Pro Audio')], profile=1,
       routes=[(0, 'analog-input', 'Line In', 'Input', 'unknown', [0], [1, 3]),
               (1, 'analog-output', 'Line Out', 'Output', 'unknown', [1], [1, 2])],
       chosen=[(0, 0), (1, 1)])
device(21, 'bluez_card.WH-1000XM4', 'WH-1000XM4', api='bluez5',
       profiles=[(0, 'off', 'Off'), (1, 'a2dp-sink', 'High Fidelity Playback (A2DP Sink, codec LDAC)'),
                 (2, 'headset-head-unit', 'Headset Head Unit (HSP/HFP, codec mSBC)')], profile=2,
       routes=[(0, 'headset-input', 'Headset', 'Input', 'yes', [0], [2]),
               (1, 'headset-output', 'Headset', 'Output', 'yes', [1], [1, 2])],
       chosen=[(0, 0)])
device(22, 'alsa_card.pci-0000_00_1f.3', 'Built-in Audio',
       profiles=[(0, 'off', 'Off'), (1, 'output:analog-stereo+input:analog-stereo', 'Analog Stereo Duplex'),
                 (2, 'output:analog-stereo', 'Analog Stereo Output'), (3, 'pro-audio', 'Pro Audio')], profile=1,
       routes=[(0, 'analog-input-internal-mic', 'Internal Microphone', 'Input', 'unknown', [0], [1]),
               (1, 'analog-input-headset-mic', 'Headset Microphone', 'Input', 'no', [0], [1]),
               (2, 'analog-output-speaker', 'Speakers', 'Output', 'unknown', [1], [1, 2]),
               (3, 'analog-output-headphones', 'Headphones', 'Output', 'no', [1], [1, 2])],
       chosen=[(0, 0), (2, 1)])
device(23, 'alsa_card.pci-0000_03_00.1', 'Radeon HDMI Audio',
       profiles=[(0, 'off', 'Off'), (1, 'output:hdmi-stereo', 'Digital Stereo (HDMI) Output'),
                 (2, 'output:hdmi-surround', 'Digital Surround 5.1 (HDMI) Output')], profile=1,
       routes=[(0, 'hdmi-output-0', 'HDMI / DisplayPort 1', 'Output', 'yes', [3], [1, 2])],
       chosen=[(0, 3)])
device(24, 'v4l2_device.integrated-camera', 'Integrated Camera', api='v4l2', cls='Video/Device')

WP, PW = 31, 30
FRONT = ['FL', 'FR']

# the Scarlett: its output and its input
node(40, {'node.name': 'alsa_output.usb-Focusrite_Scarlett_2i2.analog-stereo', 'card.profile.device': 1, 'node.description': 'Scarlett 2i2 USB Analog Stereo',
          'media.class': 'Audio/Sink', 'device.id': 20, 'factory.name': 'api.alsa.pcm.sink', 'client.id': WP},
     ins=[f'playback_{c}' for c in FRONT], outs=[f'monitor_{c}' for c in FRONT])                       # 41..44
node(45, {'node.name': 'alsa_input.usb-Focusrite_Scarlett_2i2.analog-stereo', 'card.profile.device': 0, 'node.description': 'Scarlett 2i2 USB Analog Stereo',
          'media.class': 'Audio/Source', 'device.id': 20, 'factory.name': 'api.alsa.pcm.source', 'client.id': WP},
     outs=[f'capture_{c}' for c in FRONT])                                                               # 46, 47

# music through an equalizer: Firefox, a filter-chain from PipeWire's configuration
node(50, {'node.name': 'Firefox', 'application.name': 'Firefox', 'media.name': 'AudioStream',
          'media.class': 'Stream/Output/Audio', 'client.id': 32},
     outs=[f'output_{c}' for c in FRONT])                                                                # 51, 52
node(55, {'node.name': 'effect_input.eq', 'node.description': 'Speakers EQ', 'media.class': 'Audio/Sink',
          'node.link-group': 'filter-chain-3', 'client.id': PW},
     ins=[f'playback_{c}' for c in FRONT], outs=[f'monitor_{c}' for c in FRONT])                       # 56..59
node(60, {'node.name': 'effect_output.eq', 'node.description': 'Speakers EQ', 'media.name': 'Speakers EQ output',
          'media.class': 'Stream/Output/Audio', 'node.link-group': 'filter-chain-3', 'client.id': PW},
     outs=[f'output_{c}' for c in FRONT])                                                                # 61, 62

# recording: the Scarlett's input and a MIDI keyboard into Bitwig, out to the Scarlett; Bitwig sends
# to the equalizer
node(65, {'node.name': 'Midi-Bridge', 'node.description': 'Midi-Bridge', 'media.class': 'Midi/Bridge',
          'factory.name': 'api.alsa.seq.bridge', 'client.id': WP},
     outs=['Keystep 37:(capture_0) Keystep 37 MIDI 1'], media=MIDI)                                    # 66
node(70, {'node.name': 'Bitwig Studio', 'client.id': 35},
     ins=['in_1', 'in_2', 'in_3', 'in_4', ('midi_in', MIDI)],
     outs=['out_1', 'out_2', 'out_3', 'out_4'])                                                          # 71..79

# a Bluetooth headset's microphone: its own node, then WirePlumber's loopback for it, into OBS
node(82, {'node.name': 'bluez_input.WH-1000XM4.0', 'node.description': 'WH-1000XM4', 'media.name': 'WH-1000XM4 (codec mSBC)',
          'media.class': 'Audio/Source/Internal', 'device.id': 21, 'factory.name': 'api.bluez5.sco.source', 'client.id': WP},
     outs=['capture_MONO'])                                                                              # 83
node(84, {'node.name': 'bluez_capture_internal.WH-1000XM4', 'node.description': 'Bluetooth internal capture stream for WH-1000XM4',
          'media.class': 'Stream/Input/Audio/Internal', 'node.link-group': 'loopback-7-20', 'node.passive': True,
          'target.object': 'bluez_input.WH-1000XM4.0', 'client.id': WP},
     ins=['input_MONO'], outs=['monitor_MONO'])                                                         # 85, 86
node(87, {'node.name': 'bluez_input.WH-1000XM4', 'card.profile.device': 0, 'node.description': 'WH-1000XM4', 'media.name': 'WH-1000XM4 output',
          'media.class': 'Audio/Source', 'device.id': 21, 'node.link-group': 'loopback-7-20', 'client.id': WP},
     outs=['capture_MONO'])                                                                              # 88
node(90, {'node.name': 'OBS Studio', 'application.name': 'OBS Studio', 'media.name': 'OBS Audio Capture',
          'media.class': 'Stream/Input/Audio', 'client.id': 34},
     ins=[f'input_{c}' for c in FRONT], outs=[f'monitor_{c}' for c in FRONT])                         # 91..94

# Easy Effects: mpv into its sink, through its effects, to the built-in headphones
node(95, {'node.name': 'mpv', 'application.name': 'mpv', 'media.name': 'Big Buck Bunny.mkv - mpv',
          'media.class': 'Stream/Output/Audio', 'client.id': 37},
     outs=[f'output_{c}' for c in FRONT])                                                                # 96, 97
node(100, {'node.name': 'easyeffects_sink', 'node.description': 'Easy Effects Sink', 'media.class': 'Audio/Sink',
           'factory.name': 'support.null-audio-sink', 'node.link-group': 'ee_sink_group', 'client.id': 36},
     ins=[f'playback_{c}' for c in FRONT], outs=[f'monitor_{c}' for c in FRONT])                      # 101..104
node(105, {'node.name': 'ee_soe_equalizer', 'node.description': 'Equalizer', 'media.name': 'ee_soe_equalizer',
           'node.nick': 'equalizer', 'node.link-group': 'ee_sink_group', 'client.id': 36},
     ins=[f'input_{c}' for c in FRONT], outs=[f'output_{c}' for c in FRONT])                          # 106..109
node(110, {'node.name': 'ee_soe_limiter', 'node.description': 'Limiter', 'media.name': 'ee_soe_limiter',
           'node.nick': 'limiter', 'node.link-group': 'ee_sink_group', 'client.id': 36},
     ins=[f'input_{c}' for c in FRONT], outs=[f'output_{c}' for c in FRONT])                          # 111..114
node(115, {'node.name': 'alsa_output.pci-0000_00_1f.3.analog-stereo', 'card.profile.device': 1, 'node.description': 'Built-in Audio Analog Stereo',
           'media.class': 'Audio/Sink', 'device.id': 22, 'factory.name': 'api.alsa.pcm.sink', 'client.id': WP},
     ins=[f'playback_{c}' for c in FRONT], outs=[f'monitor_{c}' for c in FRONT])                      # 116..119

# Spotify, paused, into HDMI
node(120, {'node.name': 'Spotify', 'application.name': 'Spotify', 'media.name': 'Spotify',
           'media.class': 'Stream/Output/Audio', 'client.id': 33},
     outs=[f'output_{c}' for c in FRONT], state='idle')                                                 # 121, 122
node(125, {'node.name': 'alsa_output.pci-0000_03_00.1.hdmi-stereo', 'card.profile.device': 3, 'node.description': 'Radeon HDMI / DisplayPort 1 Output',
           'media.class': 'Audio/Sink', 'device.id': 23, 'factory.name': 'api.alsa.pcm.sink', 'client.id': WP},
     ins=[f'playback_{c}' for c in FRONT], outs=[f'monitor_{c}' for c in FRONT], state='suspended')   # 126..129

# video: the camera into Firefox
node(130, {'node.name': 'v4l2_input.integrated-camera', 'node.description': 'Integrated Camera (V4L2)',
           'media.class': 'Video/Source', 'device.id': 24, 'factory.name': 'api.v4l2.source', 'client.id': WP},
     outs=['capture_1'], media=VIDEO)                                                                    # 131
node(132, {'node.name': 'Firefox', 'application.name': 'Firefox', 'media.name': 'webrtc camera',
           'media.class': 'Stream/Input/Video', 'client.id': 32},
     ins=['input_1'], media=VIDEO)                                                                       # 133

# not linked: the built-in microphone, Discord waiting to record
node(135, {'node.name': 'alsa_input.pci-0000_00_1f.3.analog-stereo', 'card.profile.device': 0, 'node.description': 'Built-in Audio Analog Stereo',
           'media.class': 'Audio/Source', 'device.id': 22, 'factory.name': 'api.alsa.pcm.source', 'client.id': WP},
     outs=[f'capture_{c}' for c in FRONT], state='suspended')                                           # 136, 137
node(140, {'node.name': 'Discord', 'application.name': 'Discord', 'media.name': 'record',
           'media.class': 'Stream/Input/Audio', 'client.id': 38},
     ins=['input_MONO'], state='idle')                                                                   # 141

# links
link(200, 50, 51, 55, 56); link(201, 50, 52, 55, 57)            # Firefox → Speakers EQ
link(202, 60, 61, 40, 41); link(203, 60, 62, 40, 42)            # Speakers EQ output → Scarlett
link(204, 45, 46, 70, 71); link(205, 45, 47, 70, 72)            # Scarlett input → Bitwig
link(206, 65, 66, 70, 75)                                       # Keystep → Bitwig's MIDI input
link(207, 70, 76, 40, 41); link(208, 70, 77, 40, 42)            # Bitwig → Scarlett
link(209, 70, 78, 55, 56); link(210, 70, 79, 55, 57)            # Bitwig's send → Speakers EQ
link(213, 82, 83, 84, 85, passive=True)                         # the headset's microphone → its loopback
link(214, 87, 88, 90, 91); link(215, 87, 88, 90, 92)            # the loopback's source → OBS
link(216, 95, 96, 100, 101); link(217, 95, 97, 100, 102)        # mpv → Easy Effects
link(218, 100, 103, 105, 106); link(219, 100, 104, 105, 107)    # its monitor → the equalizer
link(220, 105, 108, 110, 111); link(221, 105, 109, 110, 112)    # → the limiter
link(222, 110, 113, 115, 116); link(223, 110, 114, 115, 117)    # → the headphones
link(224, 120, 121, 125, 126, 'paused'); link(225, 120, 122, 125, 127, 'paused')  # Spotify, paused
link(226, 130, 131, 132, 133)                                   # camera → Firefox

# the default output and input, as WirePlumber says them (UI-ENGINE-DEVICES-05)
objs.append({'id': 15, 'type': 'PipeWire:Interface:Metadata', 'version': 3,
             'props': {'metadata.name': 'default', 'object.id': 15, 'object.serial': serial(15)},
             'metadata': [{'subject': 0, 'key': k, 'type': 'Spa:String:JSON', 'value': {'name': v}} for k, v in [
                 ('default.configured.audio.sink', 'alsa_output.usb-Focusrite_Scarlett_2i2.analog-stereo'),
                 ('default.audio.sink', 'alsa_output.usb-Focusrite_Scarlett_2i2.analog-stereo'),
                 ('default.configured.audio.source', 'bluez_input.WH-1000XM4'),
                 ('default.audio.source', 'bluez_input.WH-1000XM4')]]})

ids = [o['id'] for o in objs]
assert len(ids) == len(set(ids)), 'an id twice'
json.dump(objs, open(OUT, 'w'), indent=1)
print('showcase.json', 'nodes', sum(o['type'].endswith('Node') for o in objs),
      'links', sum(o['type'].endswith('Link') for o in objs))
