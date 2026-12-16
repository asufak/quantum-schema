import os

import psycopg


def connect():
    return psycopg.connect(os.environ["DATABASE_URL"])


def save_session(digest, token):
    with connect() as db:
        db.execute(
            "INSERT INTO sessions (digest, token) VALUES (%s, %s)",
            (digest, token),
        )


def authenticate(name, password):
    with connect() as db:
        row = db.execute("SELECT check_login(%s, %s)", (name, password)).fetchone()
    return row[0]
