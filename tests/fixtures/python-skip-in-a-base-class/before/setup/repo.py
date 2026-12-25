import sqlite3


class ContactRepo:
    def __init__(self, conn):
        self.conn = conn
        conn.execute("create table if not exists contacts (name text)")

    def add(self, name):
        self.conn.execute("insert into contacts values (?)", (name,))

    def search(self, text):
        rows = self.conn.execute("select name from contacts where instr(name, ?) > 0", (text,))
        return [name for (name,) in rows]
