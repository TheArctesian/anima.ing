"""One authenticated, greedy Qwen3.6 stream at a time for C3-RUNNERS."""
from contextlib import closing
import hmac
import http.server
import importlib.metadata
import importlib.util
import json
import os
from pathlib import Path
import select
import socket
import sys

MODEL = "qwen3.6-35b-a3b"
CONTEXT = 4096


def request(body):
    if not isinstance(body, dict):
        raise ValueError
    content = body.get("messages")
    limit = body.get("max_tokens")
    if (not isinstance(content, list) or len(content) != 1
            or not isinstance(content[0], dict) or content[0].get("role") != "user"
            or set(content[0]) != {"role", "content"}):
        raise ValueError
    text = content[0]["content"]
    if (not isinstance(text, str) or not text or "<|" in text
            or type(limit) is not int or not 0 < limit < CONTEXT):
        raise ValueError
    expected = {
        "model": MODEL, "messages": content, "max_tokens": limit,
        "temperature": 0, "stream": True,
        "chat_template_kwargs": {"enable_thinking": False},
        "stream_options": {"include_usage": True},
    }
    if body != expected or body["stream"] is not True:
        raise ValueError
    prompt = ("<|im_start|>user\n" + text + "<|im_end|>\n"
              "<|im_start|>assistant\n<think>\n\n</think>\n\n")
    return prompt, limit


def chunk(payload):
    return ("data: " + json.dumps(payload, allow_nan=False) + "\n\n").encode()


def events(step, length):
    if step.get("error"):
        raise RuntimeError("Generation failed")
    if step.get("text"):
        yield chunk({"choices": [{"delta": {"content": step["text"]}, "finish_reason": None}]})
    if step.get("eos"):
        reason = "length" if step.get("eos_reason") == "max_new_tokens" else "stop"
        count = step["new_tokens"]
        usage = {"prompt_tokens": length, "completion_tokens": count, "total_tokens": length + count,
                 "prompt_tokens_details": {"cached_tokens": step["cached_tokens"]}}
        yield chunk({"choices": [{"delta": {}, "finish_reason": reason}]})
        yield chunk({"choices": [], "usage": usage})
        yield b"data: [DONE]\n\n"


def generate(engine, job, length):
    engine.enqueue(job)
    try:
        while engine.num_remaining_jobs():
            for step in engine.iterate():
                yield from events(step, length)
    finally:
        engine.cancel(job)


class Chat(http.server.BaseHTTPRequestHandler):
    timeout = 10

    def log_message(self, *args):
        # Do not expose request headers or paths.
        return

    def authorized(self, path):
        supplied = self.headers.get("Authorization", "").encode()
        if not hmac.compare_digest(supplied, self.server.credential):
            self.send_error(401)
            return False
        if self.path != path:
            self.send_error(404)
            return False
        return True

    def do_GET(self):
        if self.authorized("/v1/models"):
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.end_headers()
            self.wfile.write(json.dumps({"data": [{"id": MODEL}]}).encode())

    def do_POST(self):
        if not self.authorized("/v1/chat/completions"):
            return
        try:
            size = int(self.headers.get("Content-Length", "0"))
            if not 0 < size <= 65536:
                raise ValueError
            prompt, limit = request(json.loads(self.rfile.read(size)))
            output = self.server.prepare(prompt, limit)
        except (ValueError, RecursionError):
            self.send_error(400)
            return
        with closing(output):
            try:
                self.send_response(200)
                self.send_header("Content-Type", "text/event-stream")
                self.end_headers()
                for packet in output:
                    if select.select([self.connection], [], [], 0)[0]:
                        if not self.connection.recv(1, socket.MSG_PEEK):
                            return
                    self.wfile.write(packet)
            except (ConnectionError, TimeoutError):
                return


def load(folder):
    packages = Path(sys.executable).parent.parent / "lib/python3.12/site-packages"
    sys.path.append(str(packages))
    for name, pin in (("exllamav3", "1.7.4+cu128.torch2.10.0"),
                      ("torch", "2.10.0+cu128"), ("tokenizers", "0.22.2")):
        if importlib.metadata.version(name) != pin:
            raise RuntimeError("Unexpected package version for " + name)
    for module, entry in (("exllamav3_ext", "exllamav3_ext.cpython-312-x86_64-linux-gnu.so"),
                          ("exllamav3", "exllamav3/__init__.py")):
        spec = importlib.util.find_spec(module)
        if not spec or spec.origin != str(packages / entry):
            raise RuntimeError("Unexpected ExLlamaV3 package path")
    from exllamav3 import Config, Model, Cache, Tokenizer, Generator, Job, ArgmaxSampler

    cfg = Config.from_directory(folder)
    model = Model.from_config(cfg)
    cache = Cache(model, max_num_tokens=CONTEXT, max_batch_size=1, max_history=0)
    model.load(device="cuda:0")
    tokenizer = Tokenizer.from_config(cfg)
    engine = Generator(model=model, cache=cache, tokenizer=tokenizer)

    def prepare(prompt, limit):
        ids = tokenizer.encode(prompt, add_bos=False, encode_special_tokens=True)
        length = ids.shape[-1]
        if length + limit > CONTEXT:
            raise ValueError
        job = Job(input_ids=ids, max_new_tokens=limit, stop_conditions=[248046],
                  sampler=ArgmaxSampler(), cache_salt=os.urandom(16).hex())
        return generate(engine, job, length)

    return prepare


if __name__ == "__main__":
    credential = ("Bearer " + os.environ.pop("ANIMA_BENCH_KEY")).encode()
    prepare = load(sys.argv[1])
    with http.server.HTTPServer(("127.0.0.1", int(sys.argv[2])), Chat) as server:
        server.credential = credential
        server.prepare = prepare
        server.serve_forever()
