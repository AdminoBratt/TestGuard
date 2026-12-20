import pytest


def _importorskip(name):
    return True, pytest.mark.skipif(False, reason=name)


has_cf, requires_cf = _importorskip("cftime")
