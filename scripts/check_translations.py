from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]
FR = ROOT / "content" / "fr"
EN = ROOT / "content" / "en"


def markdown_files(base):
    return {path.relative_to(base) for path in base.rglob("*.md")}


fr_files = markdown_files(FR)
en_files = markdown_files(EN)
missing_en = sorted(fr_files - en_files)
missing_fr = sorted(en_files - fr_files)

if missing_en or missing_fr:
    print("Translation check failed.")
    for path in missing_en:
        print(f"Missing English version: content/en/{path.as_posix()}")
    for path in missing_fr:
        print(f"Missing French version: content/fr/{path.as_posix()}")
    sys.exit(1)

print(f"Translation check passed: {len(fr_files)} French and {len(en_files)} English Markdown files.")
