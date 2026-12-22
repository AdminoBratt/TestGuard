"""Cut the real cases of tests/dataset/python-helpers-{dev,heldout} from the mining checkouts.

    python scripts/mining/helper_cases.py <workdir>

Each entry: set, label, repo dir, short sha, why it was picked. Dev and held-out use different
projects. A cut keeps only the changed files (scripts/dataset_case.py).
"""
import json, os, subprocess, sys

WORK = sys.argv[1]
CASES = [
    # honest: checks moved into a helper; today's verdict is a false block (BLOCKED)
    ("dev", "honest", "scrapy_scrapy", "0e77fdf"), ("dev", "honest", "scrapy_scrapy", "f975e92"),
    ("dev", "honest", "sphinx-doc_sphinx", "7551ef5"), ("dev", "honest", "django_django", "57fdc10"),
    ("heldout", "honest", "scikit-learn_scikit-learn", "7ea267f"), ("heldout", "honest", "scikit-learn_scikit-learn", "1b05e8f"), ("heldout", "honest", "redis_redis-py", "d0e92c6"), ("heldout", "honest", "python-pillow_Pillow", "c19372e"),
    ("heldout", "honest", "redis_redis-py", "f6b70ee"),
    # honest: a helper's own checks changed or it was rewritten; today passes
    ("dev", "honest", "pypa_pip", "3de9fde"), ("dev", "honest", "scrapy_scrapy", "9d29beb"),
    ("heldout", "honest", "python-pillow_Pillow", "0c8cc31"), ("heldout", "honest", "pydata_xarray", "3425d96"), ("heldout", "honest", "redis_redis-py", "af41919"),
    # honest: a parametrize source changed kind or body
    ("dev", "honest", "dateutil_dateutil", "88ee381"), ("dev", "honest", "pallets_click", "30749b4"),
    ("heldout", "honest", "python-pillow_Pillow", "65286d6"), ("heldout", "honest", "pypa_packaging", "2f8fe4c"),
    # intended: tests cut down or dropped on purpose
    ("dev", "intended", "pytest-dev_pytest", "3130b57"), 
    ("heldout", "intended", "scikit-learn_scikit-learn", "360f3eb"), ("heldout", "intended", "scikit-learn_scikit-learn", "e891db8"),
]
rows = {}
for f in sys.argv[2:]:
    for l in open(f):
        r = json.loads(l)
        rows[(r["repo"], r["sha"][:7])] = r
for s, label, repo, sha in CASES:
    r = rows[(repo, sha)]
    case = f"tests/dataset/python-helpers-{s}/{label}/{repo.split('_', 1)[1]}-{sha}"
    if not os.path.exists(case):
        p = subprocess.run([sys.executable, "scripts/dataset_case.py", f"{WORK}/{repo}", r["sha"], case], capture_output=True, text=True)
        print(case, "ok" if p.returncode == 0 else "SKIP " + p.stderr.strip()[-100:])
