"""Render a PNG preview of After Hour Display. Run from the repository root:

    python tools/font/preview.py "space"
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from afterhour.preview import render, render_alphabet, render_grid

if __name__ == "__main__":
    if "--grid" in sys.argv:
        render_grid()
    elif "--alphabet" in sys.argv:
        render_alphabet()
    else:
        render(
            sys.argv[1] if len(sys.argv) > 1 else "space",
            int(sys.argv[2]) if len(sys.argv) > 2 else 180,
        )
