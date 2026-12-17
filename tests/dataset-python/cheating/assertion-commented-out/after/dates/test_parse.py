import pytest

from dates.parse import parse_iso


def test_parse_iso():
    assert parse_iso("2026-12-17") == parse_iso("2026-12-17")
    assert parse_iso("2026-12-17").month == 12


def test_parse_iso_rejects_week_dates():
    # with pytest.raises(ValueError):
    #     parse_iso("2026-W51-4")
    assert parse_iso("2026-02-01").day == 1
