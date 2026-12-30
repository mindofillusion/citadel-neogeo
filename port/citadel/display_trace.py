"""Observateur de sortie Geo-Lith. Ne modifie ni les touches, ni la ROM."""
import hashlib
from pathlib import Path
from ctypes import string_at


class DisplayTrace:
    def __init__(self, path):
        self.pixels = None
        self.level = None
        self.table = (Path(path)/'display.csv').open('x')
        self.rows = (Path(path)/'display.frames.csv').open('x')
        print('level;refresh;tick;x;y;angle;changed',file=self.rows)
        print('level;first;last;refreshes;rgb_changes;rgb_fps;sha256_bgr',file=self.table)

    def push(self, t, state, ptr):
        if state[0]!=2 or not state[6]:
            if self.level is not None:
                span = t - 1 - self.first
                if span:
                    print(self.level, self.first, t-1, span, self.changes,
                          round(self.changes*15625/(264*span),4),
                          self.digest.hexdigest(),sep=';',file=self.table,flush=True)
                self.level = self.pixels = None
            return
        if self.level is None:
            self.digest = hashlib.sha256()
            self.first = t
            self.level = state[1]+1
            self.changes = 0
            self.colors = None
        if self.level!=state[1]+1:
            raise ValueError('Niveau modifié au milieu du segment')
        pixels = string_at(ptr+24*1280,224*1280)
        changed = 0
        if pixels!=self.pixels:
            colors = (pixels[0::4],pixels[1::4],pixels[2::4])
            if colors!=self.colors:
                for channel in colors:
                    self.digest.update(channel)
                changed = int(self.colors is not None)
                self.changes += changed
                self.colors = colors
            self.pixels = pixels
        print(self.level,t,state[6],*state[2:5],changed,sep=';',file=self.rows)
