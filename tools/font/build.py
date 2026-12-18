"""Build After Hour Display. Run from the repository root:

    python tools/font/build.py
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from afterhour.build import build

if __name__ == "__main__":
    build()
