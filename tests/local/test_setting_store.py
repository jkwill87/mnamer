from pathlib import Path

import pytest

from mnamer.setting_store import SettingStore
from mnamer.types import MediaType, ProviderType
from tests import DEFAULT_SETTINGS

pytestmark = pytest.mark.local


@pytest.mark.parametrize(
    "item", DEFAULT_SETTINGS.items(), ids=tuple(DEFAULT_SETTINGS.keys())
)
def test_as_dict(item):
    settings = SettingStore()
    k, v = item
    assert settings.as_dict()[k] == v


@pytest.mark.parametrize(
    "api", (ProviderType.TMDB, ProviderType.OMDB), ids=("TMDB", "OMDB")
)
def test_api_for__movie(api: ProviderType):
    settings = SettingStore(movie_api=api)
    assert settings.api_for(MediaType.MOVIE) is api


@pytest.mark.parametrize("api", ProviderType)
def test_api_key_for(api: ProviderType):
    settings = SettingStore()
    setattr(settings, f"api_key_{api.value}", "xxx")
    assert settings.api_key_for(api) == "xxx"


@pytest.fixture
def config_dir(tmp_path, monkeypatch):
    monkeypatch.chdir(tmp_path)
    monkeypatch.setattr(Path, "home", lambda: tmp_path / "home")
    config_home = tmp_path / "用户 settings"
    monkeypatch.setenv("XDG_CONFIG_HOME", str(config_home))
    directory = config_home / "mnamer"
    directory.mkdir(parents=True)
    return directory


def load_settings(monkeypatch, *args):
    monkeypatch.setattr("sys.argv", ["mnamer", *args])
    settings = SettingStore()
    settings.load()
    return settings


def test_xdg_config(config_dir, monkeypatch):
    (config_dir / "mnamer-v2.json").write_text('{"movie_format": "xdg"}')
    assert load_settings(monkeypatch).movie_format == "xdg"
    assert load_settings(monkeypatch, "--movie-format=cli").movie_format == "cli"


@pytest.mark.parametrize("value", [None, "", "relative"])
def test_xdg_config_default(config_dir, monkeypatch, value):
    if value is None:
        monkeypatch.delenv("XDG_CONFIG_HOME")
    else:
        monkeypatch.setenv("XDG_CONFIG_HOME", value)
    directory = Path.home() / ".config" / "mnamer"
    directory.mkdir(parents=True)
    (directory / "mnamer-v2.json").write_text('{"movie_format": "default"}')
    assert load_settings(monkeypatch).movie_format == "default"


def test_config_precedence(config_dir, tmp_path, monkeypatch):
    (config_dir / "mnamer-v2.json").write_text('{"movie_format": "xdg"}')
    Path.home().mkdir()
    (Path.home() / ".mnamer-v2.json").write_text('{"movie_format": "home"}')
    assert load_settings(monkeypatch).movie_format == "home"

    child = tmp_path / "child"
    child.mkdir()
    monkeypatch.chdir(child)
    (tmp_path / ".mnamer-v2.json").write_text('{"movie_format": "parent"}')
    assert load_settings(monkeypatch).movie_format == "parent"

    explicit = tmp_path / "custom.json"
    explicit.write_text('{"movie_format": "explicit"}')
    settings = load_settings(monkeypatch, "--config-path", str(explicit))
    assert settings.movie_format == "explicit"


def test_config_ignore_skips_reading_xdg_file(config_dir, monkeypatch):
    (config_dir / "mnamer-v2.json").write_text("invalid JSON")
    assert load_settings(monkeypatch, "--config-ignore").config_ignore
