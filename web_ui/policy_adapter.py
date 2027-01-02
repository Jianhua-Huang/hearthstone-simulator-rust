"""Keep the trained vocabulary intact, but read public card facts from this Rust build."""
import sys
from functools import lru_cache
from types import SimpleNamespace

from hs_train import web_policy


@lru_cache(maxsize=1)
def catalog():
    # Loading a newly sorted cards.tsv as the vocabulary would move trained embeddings.
    api = SimpleNamespace(root=web_policy.LIB, card_index_tsv=lambda: index)
    return web_policy.RuntimeCatalog(api, 8192)


if __name__ == "__main__":
    size = int(sys.stdin.buffer.readline())
    index = sys.stdin.buffer.read(size)
    if len(index) != size:
        raise EOFError("incomplete simulator card index")
    web_policy.catalog = catalog
    web_policy.main()
