"""Check a release tag and compare the packaged crate with crates.io."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tarfile
import time
import tomllib
import urllib.error
import urllib.request


ROOT = Path(__file__).resolve().parent.parent


def command(*args):
    return subprocess.check_output(args, cwd=ROOT, text=True).strip()


def reuse_main_ci(repository, sha):
    actions = f"repos/{repository}/actions"
    start = time.monotonic()
    announced = None
    while True:
        response = json.loads(command(
            "gh", "api", "--method", "GET", f"{actions}/workflows/ci.yml/runs",
            "-f", "branch=main", "-f", "event=push", "-f", f"head_sha={sha}",
        ))
        run = next((run for run in response["workflow_runs"] if (
            run["head_sha"] == sha and run["head_branch"] == "main" and run["event"] == "push"
        )), None)
        elapsed = time.monotonic() - start
        if run is None:
            if elapsed >= 90:
                print(f"No main CI run found for {sha}. Running full CI for the release.")
                return False
        else:
            url = run["html_url"]
            if announced != url:
                print(f"Checking main CI for {sha}: {url}", flush=True)
                announced = url
            if run["status"] == "completed":
                conclusion = run["conclusion"]
                if conclusion == "cancelled":
                    print("Main CI was cancelled. Running full CI for the release.")
                    return False
                if conclusion != "success":
                    raise ValueError(f"Main CI concluded {conclusion}: {url}")
                jobs = json.loads(command(
                    "gh", "api", f"{actions}/runs/{run['id']}/attempts/{run['run_attempt']}/jobs?per_page=100",
                ))["jobs"]
                if any(job["name"] == "Full CI" and job["conclusion"] == "success" for job in jobs):
                    return True
                print("Main CI has no successful Full CI job. Running full CI for the release.")
                return False
        if elapsed >= 90 * 60:
            raise ValueError(f"Timed out waiting for main CI for {sha}")
        time.sleep(15)


def verify(tag, require_published=False):
    manifest = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    package = manifest["package"]
    version = package["version"]
    if not re.fullmatch(r"v\d+\.\d+\.\d+", tag) or tag != f"v{version}":
        raise ValueError(f"Tag {tag!r} must match package version v{version}")
    head = command("git", "rev-parse", "HEAD")
    tagged = command("git", "rev-parse", f"refs/tags/{tag}^{{commit}}")
    if head != tagged:
        raise ValueError("The release tag must point to the checked-out commit")
    if command("git", "status", "--porcelain", "--untracked-files=normal"):
        raise ValueError("The release checkout must be clean")
    metadata = json.loads(command("cargo", "metadata", "--no-deps", "--format-version", "1", "--locked"))
    crate = Path(metadata["target_directory"]) / "package" / f"{package['name']}-{version}.crate"
    with tarfile.open(crate, "r:gz") as archive:
        vcs = json.load(archive.extractfile(f"{package['name']}-{version}/.cargo_vcs_info.json"))
    if vcs.get("git", {}).get("sha1") != head or vcs.get("git", {}).get("dirty", False):
        raise ValueError("The packaged crate must record the clean release commit; rerun cargo package")
    checksum = hashlib.sha256(crate.read_bytes()).hexdigest()
    url = f"https://crates.io/api/v1/crates/{package['name']}/{version}"
    request = urllib.request.Request(url, headers={"User-Agent": f"kartis-release-check/{version}"})
    try:
        with urllib.request.urlopen(request, timeout=60) as response:
            published = json.load(response)["version"]
    except urllib.error.HTTPError as error:
        if error.code != 404:
            raise
        published = None
    if published is None and require_published:
        raise ValueError(f"{package['name']} {version} is not published on crates.io")
    if published is not None:
        if published["checksum"] != checksum:
            raise ValueError("The crates.io checksum differs from the release package")
        if published["yanked"]:
            raise ValueError("The published version is yanked")
    manifest_path = crate.parent / "release.json"
    if require_published:
        record = {"name": package["name"], "version": version, "checksum": checksum, "source_commit": head}
        manifest_path.write_text(json.dumps({"tag": tag, "packages": [record]}, indent=2) + "\n",
                                 encoding="utf-8", newline="\n")
    result = {
        "exists": str(published is not None).lower(),
        "crate_path": str(crate),
        "version": version,
        "checksum": checksum,
        "checksum_path": str(crate.parent / "SHA256SUMS"),
        "source_commit": head,
    }
    (crate.parent / "SHA256SUMS").write_text(f"{checksum}  {crate.name}\n", encoding="utf-8", newline="\n")
    output = os.environ.get("GITHUB_OUTPUT")
    if require_published:
        result["manifest_path"] = str(manifest_path)
    if output:
        with open(output, "a", encoding="utf-8") as stream:
            for key, value in result.items():
                stream.write(f"{key}={value}\n")
    print(json.dumps(result, indent=2))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    check = commands.add_parser("verify")
    check.add_argument("--tag", required=True)
    check.add_argument("--require-published", action="store_true")
    main_ci = commands.add_parser("check-main-ci")
    main_ci.add_argument("--sha", required=True)
    args = parser.parse_args()
    try:
        if args.command == "verify":
            verify(args.tag, args.require_published)
        else:
            reuse = reuse_main_ci(os.environ["GITHUB_REPOSITORY"], args.sha)
            with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as stream:
                stream.write(f"reuse={str(reuse).lower()}\n")
    except (ValueError, KeyError, OSError, tarfile.TarError, subprocess.CalledProcessError) as error:
        print(f"Release verification failed: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
