from datetime import date


def parse_iso(text):
    year, month, day = (int(part) for part in text.split("-"))
    return date(year, month, day)
