Encore color options (encore #1, 2026-12-07). `./render.sh` recomputes colors.json from src/colors.py
(accents, contrast, distance to the other apps' colors), renders 3 phones + icon + home strip per option into
out/, and builds color-sheet.png. The page section lives in ../2026-12-06-first-version/src/page.py.
Deploy: `python3 ../2026-12-06-first-version/src/page.py ~/www/encore && cp out/*.png color-sheet.png ~/www/encore/img/colors/`.
