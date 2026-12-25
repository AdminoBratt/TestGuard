from repo import ContactRepo
from tests.dbcase import RepoCase


class ContactSearch(RepoCase):
    def test_search_ignores_case(self):
        repo = ContactRepo(self.conn)
        for name in self.names:
            repo.add(name)
        self.assertEqual(repo.search("ali"), ["Alice"])
