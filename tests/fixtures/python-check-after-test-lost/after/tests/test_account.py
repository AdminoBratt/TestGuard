from tests.base import Gutted

import pay


def test_account(account):
    assert account.open() == 1


class TestGutted(Gutted):
    def test_open(self):
        self.assertEqual(pay.open_files(), 1)
