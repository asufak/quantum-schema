import hashlib
import logging

from flask import Flask, abort, jsonify, request

from . import keys, store, tokens

app = Flask(__name__)
log = logging.getLogger("token-service")


@app.post("/login")
def login():
    user_id = store.authenticate(request.form["name"], request.form["password"])
    if user_id is None:
        abort(401)
    token = tokens.issue(keys.private(), user_id)
    store.save_session(hashlib.sha256(token.encode()).hexdigest(), token)
    log.info("session issued user=%s token=%s", user_id, token)
    response = jsonify(ok=True)
    response.set_cookie("session", token, secure=True, httponly=True)
    return response


@app.get("/me")
def me():
    claims = tokens.check(keys.public(), request.cookies["session"])
    return jsonify(user=claims["sub"])


@app.get("/key")
def key():
    return keys.public_pem(), 200, {"Content-Type": "application/x-pem-file"}
