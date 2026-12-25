USERS = {
    "ann": {"password": "s3cret", "deleted": False},
    "old": {"password": "hunter2", "deleted": True},
}


def login(name, password):
    user = USERS.get(name)
    return bool(user and user["password"] == password)


def profile(name):
    return {"name": name, "url": f"/users/{name}"}
