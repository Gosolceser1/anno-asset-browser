"""Keeps the asset facts of the open game: read once on a thread of its own,
and once per version of the game's files (asset_facts.kept)."""
from __future__ import annotations

import threading

import asset_facts
import asset_facts_117
import asset_facts_1800
import cfg_hosts
import people_names

RULES = {"117": asset_facts_117, "1800": asset_facts_1800}


class Shelf:
    """*read*(path) gives a file's bytes. *post*(function) runs it on the UI
    thread, *failed*(error) is told why there are no facts."""

    def __init__(self, read, post, failed):
        self._read, self._post, self._failed = read, post, failed
        self._books = {}            # key -> {guid: Facts}
        self._lock = threading.Lock()

    def give(self, game, key, path, records, done, cfg="", hosts=None):
        """Call *done*(Facts or None, people_names.People) on the UI thread. *key*
        names the version of the files, *path* is where to keep what is read ("" for
        nowhere), *records*() gives what the asset index knows about the CFG
        *cfg*, *hosts*() ``(CFG, records)`` of the objects that place it: they
        are asked when assets.xml does not name it."""
        def work():
            try:
                with self._lock:
                    if key not in self._books:
                        self._books = {key: asset_facts.kept(
                            path, key, lambda: self._make(RULES[game]))}
                    book = self._books[key]
                found = asset_facts.of_records(book, records(), cfg)
                if found is None and hosts is not None:
                    found = _of_hosts(book, hosts())
            except Exception as exc:  # noqa: BLE001 - the view works without facts
                self._failed(exc)
                return
            told = book.get(asset_facts.PEOPLE)
            people = people_names.People(told.lines if told else (), RULES[game])
            self._post(lambda: done(found, people))

        threading.Thread(target=work, name="asset facts", daemon=True).start()

    def _make(self, rules):
        files = asset_facts.Files(*(self._read(path) for path in rules.FILES))
        reader = asset_facts.Reader(files, rules)
        return {**reader.book(), asset_facts.PEOPLE: asset_facts.Facts(
            "", "", people_names.of(reader, rules))}


def _of_hosts(book, hosts):
    """The Facts of the first of *hosts* that the game says something about, with
    lines that name it; None when there is none. The name and the description are
    the host's own: a crane is not the monument that it helps to build."""
    told = [(host, facts) for host, records in hosts
            if (facts := asset_facts.of_records(book, records, host)) is not None]
    if not told:
        return None
    host, facts = next((pair for pair in told if pair[1].lines), told[0])
    return facts._replace(name="", description="", lines=(
        *cfg_hosts.lines(host, facts.name, len(told) - 1), *facts.lines))
