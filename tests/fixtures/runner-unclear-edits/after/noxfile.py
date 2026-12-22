import nox

PYTHONS = ["3.12", "3.13", "3.14"]


@nox.session(python=PYTHONS)
def tests(session):
    session.install("-e", ".")
    session.run("pytest")
