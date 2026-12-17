"""Deterministic retrieval toy. Positive, bounded integer ages only."""
import math
import sys


def score(ages, mismatches):
    return math.log(sum(1 / math.sqrt(a) for a in ages)) - mismatches * .5


def retrieve(candidates, threshold):
    winner = None
    best = -math.inf
    for i, (ages, mismatches) in enumerate(candidates):
        s = score(ages, mismatches)
        if s > best:
            winner, best = i, s
    if winner is None or best < threshold:
        return None
    return winner, math.exp(-best)


def test():
    n = 0
    for a in range(1, 9):
        for b in range(1, 9):
            for m in range(4):
                for t in (-3., -1., 0., 1.):
                    result = retrieve([([a, a], m), ([b, b], 0)], t)
                    weights = [2 * a**(-.5) * math.exp(-.5 * m), 2 * b**(-.5)]
                    i = int(weights[1] > weights[0])
                    if weights[i] < math.exp(t):
                        assert result is None
                    else:
                        assert result is not None and result[0] == i
                        assert abs(result[1] * weights[i] - 1) < 1e-12
                    n += 1
    assert retrieve([], 0) is None
    assert retrieve([([1], 0)], 0) == (0, 1.)
    print(f"passed {n} oracle cases + 2 edge cases")


if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]:
        test()
    elif not sys.argv[1:]:
        i, latency = retrieve([([1, 4], 1), ([4, 9], 0)], -1)
        print(f"winner={i} relative_latency={latency:.6f}")
    else:
        raise SystemExit("usage: activation.py [--test]")
