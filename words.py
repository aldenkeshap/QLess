# from urllib.request import urlopen
from json import loads
from string import ascii_lowercase
from subprocess import run

with open("words-corncob.txt") as f:
    corncob = set(filter(bool, f.read().split()))

with open("words-scrabble.txt") as f:
    scrabble = set(filter(bool, f.read().split()))

words = []
for letter in ascii_lowercase:
    for l in range(3, 12 + 1):
        print(letter, l)
        r = run(
            [
                "curl",
                f"https://scrabble.merriam.com/lapi/1/sbl_finder/get_limited_data?mode=wfd&type=begins&rack={letter}&len={l}",
            ],
            capture_output=True,
        )
        j = loads(r.stdout.decode())
        words += [w.upper() for w in j["data"]]
with open("words-full.txt", "w") as f:
    f.write("\n".join(words))

words = set(words)

with open("words-common.txt", "w") as f:
    f.write("\n".join(words & corncob))
