"""Rebuild the original geometric demo thumbnails using only Python's stdlib."""
from pathlib import Path
import math
import struct
import zlib

ROOT = Path(__file__).resolve().parents[1] / "assets"
(ROOT / "art").mkdir(parents=True, exist_ok=True)
(ROOT / "icons").mkdir(parents=True, exist_ok=True)

ICONS = {
    "download": '<path d="M12 3v12m-5-5 5 5 5-5M4 16v5h16v-5"/>',
    "plus": '<path d="M12 5v14M5 12h14"/>',
    "grid": '<rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><rect x="14" y="14" width="7" height="7" rx="1.5"/>',
    "settings": '<path d="M4 7h16M4 17h16"/><circle cx="9" cy="7" r="3" fill="white"/><circle cx="15" cy="17" r="3" fill="white"/>',
    "pause": '<path d="M8 5v14M16 5v14"/>',
    "play": '<path d="m8 4 12 8-12 8Z"/>',
    "close": '<path d="m6 6 12 12M6 18 18 6"/>',
    "retry": '<path d="M20 10a8 8 0 1 0-1 7M20 3v7h-7"/>',
    "check": '<path d="m5 12 4 4L19 6"/>',
    "alert": '<path d="m12 3 10 18H2ZM12 9v5m0 3v1"/>',
    "folder": '<path d="M3 6h7l2 2h9v12H3Z"/>',
    "link": '<path d="m10 14 4-4m-7 5-2 2a4 4 0 0 0 6 5l4-4m-6-9 4-4a4 4 0 0 1 6 6l-2 2"/>',
    "arrow": '<path d="M4 12h16m-6-6 6 6-6 6"/>',
    "chevron": '<path d="m9 5 7 7-7 7"/>',
    "trash": '<path d="M3 6h18M9 6V3h6v3M6 6l1 15h10l1-15M10 10v7m4-7v7"/>',
    "clock": '<circle cx="12" cy="12" r="9"/><path d="M12 6v6l4 2"/>',
    "film": '<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M7 4v16M17 4v16M3 9h4m-4 6h4m10-6h4m-4 6h4"/>',
    "music": '<path d="M9 18V5l12-2v13M9 8l12-2"/><ellipse cx="6" cy="18" rx="3" ry="3"/><ellipse cx="18" cy="16" rx="3" ry="3"/>',
    "search": '<circle cx="10" cy="10" r="6"/><path d="m15 15 6 6"/>',
    "info": '<circle cx="12" cy="12" r="9"/><path d="M12 11v6m0-10v1"/>',
    "terminal": '<rect x="2" y="4" width="20" height="16" rx="2"/><path d="m6 9 3 3-3 3m6 0h5"/>',
}
for name, body in ICONS.items():
    (ROOT / "icons" / f"{name}.svg").write_text(f'<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">{body}</svg>')

W, H = 384, 216
def rgb(hex):
    return tuple(int(hex[i:i+2], 16) for i in (0, 2, 4))
def chunk(tag, data):
    return struct.pack('>I', len(data)) + tag + data + struct.pack('>I', zlib.crc32(tag + data) & 0xffffffff)
def art(index, top, bottom, sun, hills):
    a, b = rgb(top), rgb(bottom)
    pixels = [[tuple(int(a[c]*(1-y/H)+b[c]*y/H) for c in range(3)) for x in range(W)] for y in range(H)]
    def circle(x, y, r, color):
        color = rgb(color)
        for yy in range(max(0, y-r), min(H, y+r+1)):
            for xx in range(max(0, x-r), min(W, x+r+1)):
                if (xx-x)**2+(yy-y)**2 <= r*r: pixels[yy][xx] = color
    def poly(points, color):
        color = rgb(color)
        for y in range(H):
            crossings = []
            for (x1,y1),(x2,y2) in zip(points, points[1:]+points[:1]):
                if (y1<=y<y2) or (y2<=y<y1): crossings.append(int(x1+(y-y1)*(x2-x1)/(y2-y1)))
            crossings.sort()
            for l,r in zip(crossings[::2],crossings[1::2]):
                for x in range(max(0,l), min(W,r)): pixels[y][x] = color
    circle(284, 57, 24, sun)
    if index == 2:
        poly([(0,145),(384,145),(384,216),(0,216)], '8e5942')
        poly([(42,94),(215,94),(215,183),(42,183)], 'c38f65')
        circle(130,139,55,'253a3a'); circle(130,139,43,'324b47'); circle(130,139,15,'dfa95c');circle(130,139,4,'f6dfb0')
        poly([(273,90),(285,90),(285,157),(261,157),(261,149),(273,149)], 'e8c296')
        poly([(258,167),(312,167),(303,186),(265,186)], 'f0ddbd')
    elif index == 3:
        poly([(0,155),(384,155),(384,216),(0,216)], 'bfaa8c')
        poly([(55,40),(304,40),(304,168),(55,168)], '253e46')
        poly([(68,53),(290,53),(290,151),(68,151)], '182e36')
        for y,w in [(72,92),(88,150),(104,112),(120,164)]:
            poly([(85,y),(85+w,y),(85+w,y+4),(85,y+4)], '79b9a8' if y%16==8 else 'd6b17a')
        poly([(30,170),(328,170),(349,188),(16,188)], 'e5d5bc')
    elif index == 5:
        for x in range(10,384,52):
            poly([(x,25),(x+40,25),(x+40,198),(x,198)], '48615b')
            for y in range(36,195,46):
                for k,col in enumerate(['d5b789','b36946','768e6d','dacbb0']):
                    poly([(x+3+k*9,y),(x+10+k*9,y),(x+10+k*9,y+34),(x+3+k*9,y+34)],col)
    else:
        poly([(0,130),(75,61),(160,130),(230,91),(384,149),(384,216),(0,216)],hills[0])
        poly([(0,164),(112,112),(207,159),(300,119),(384,151),(384,216),(0,216)],hills[1])
        poly([(0,199),(95,158),(188,184),(289,156),(384,190),(384,216),(0,216)],hills[2])
        if index == 4:
            poly([(0,142),(384,162),(384,216),(0,216)], '4c8992')
            for y in (169,184,202): poly([(15,y),(300,y+2),(280,y+4),(20,y+2)],'94bab5')
        elif index == 1:
            for x,y in [(48,113),(94,101),(133,130),(180,121)]:
                poly([(x,y),(x+38,y),(x+38,y+54),(x,y+54)],'e6c8a6')
                poly([(x-6,y),(x+19,y-22),(x+44,y)],'5b5b4e')
        else:
            poly([(173,168),(203,168),(245,216),(109,216)],'9fac8d')
    raw = b''.join(b'\x00'+bytes(v for p in row for v in p) for row in pixels)
    (ROOT/'art'/f'{index}.png').write_bytes(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',W,H,8,2,0,0,0))+chunk(b'IDAT',zlib.compress(raw,9))+chunk(b'IEND',b''))

for i, args in enumerate([
    ('b6c8b5','e1ddbc','f6e5b6',['7d9c89','527c6b','305b52']),
    ('c8cebd','ebd8b2','f9e5ba',['8d9a85','627e6c','435f52']),
    ('40564e','9c8460','edd6a0',[]),
    ('92aca7','d2c4a6','e8d8b6',[]),
    ('a5c9cd','e5dfb8','f7e4b3',['739899','527d82','376269']),
    ('8fa08a','c9b98f','efdbb3',[]),
]): art(i,*args)

