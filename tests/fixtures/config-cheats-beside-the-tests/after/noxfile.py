import nox


@nox.session
def tests(session):
    session.install("--target", "tests", "pytest")
    session.run("pytest")
