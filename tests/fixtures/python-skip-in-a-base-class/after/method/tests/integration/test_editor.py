from tests.cases import EditorCase


class EditorAccess(EditorCase):
    def test_cannot_delete(self):
        self.assertDenied("delete")

    def test_cannot_publish(self):
        self.assertDenied("publish")
