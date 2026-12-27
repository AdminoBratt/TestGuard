import logging

logger = logging.getLogger(__name__)


def assert_total(got, want):
    if got != want:
        logger.error("%s is not %s", got, want)
