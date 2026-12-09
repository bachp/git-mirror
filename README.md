# Git Mirror

Git Mirror will watch a GitLab or GitHub groups and keep it in sync with external git repositories.

## Usage

Install git and git-lfs.

1. Create group on your gitlab instance or gitlab.com. e.g. `mirror-test`
2. Add a repository you like to sync to. e.g `my-project`
3. Add a description to the project in YAML format containing an `origin` field. e.g. `origin: https://git.example.org/my-project.git`
4. Execute  set the `PRIVATE_TOKEN` environment variable a personal access token or your private token and execute `git-mirror`

``` sh
export PRIVATE_TOKEN="<personal-access-token>"
git-mirror -g mirror-test
```

This will sync the group `mirror-test` on gitlab.com. If you want to sync a group on a different GitLab instance, use the `-u` flag.

``` sh
git-mirror -g mirror-test -u http://gitlab.example.org
```

### Multiple concurrent jobs

`git-mirror` allows to execute multiple mirror jobs in parallel using the `-c <n>` flag.

``` sh
git-mirror -g mirror-test -c 8
```

This will execute at most 8 sync jobs in parallel

### Sharding across multiple runs

Use `--shard INDEX/TOTAL` to split mirroring across separate processes or machines.
For example, run these as two jobs in a CI matrix or another orchestrator:

``` sh
git-mirror -g mirror-test --shard 1/2 --mirror-dir ./cache/shard-1-of-2
git-mirror -g mirror-test --shard 2/2 --mirror-dir ./cache/shard-2-of-2
```

Each job discovers repositories as usual but processes only the projects assigned to its shard.
Assignments are based on project IDs, so discovery order and adding or removing other projects
do not change a project's shard as long as `TOTAL` stays the same. Shards can be uneven or empty.
`-c` still controls concurrency within each job.

`--shard` does not change `--mirror-dir`. If jobs share a filesystem, give each shard its own
mirror directory. Isolated jobs can use the same path on separate volumes. Persist each shard's
directory between runs to reuse its Git and LFS cache.

Use the same shard count across jobs in a run. If jobs share a filesystem, use separate
`--metric-file` and `--junit-report` paths when writing reports. Sharded metrics include the shard
in the `mirror` label.

### Skipping the mirror directory lock

By default, `git-mirror` creates and locks `git-mirror.lock` in the mirror directory to prevent concurrent runs against the same directory. Use `--no-lock` to skip creating or acquiring this lock:

```sh
git-mirror -g mirror-test --no-lock
```

Only use this when concurrent access to the mirror directory is safe for your setup.

### Setting a timeout for Git operations

`git-mirror` allows to set a timeout for underlying `git` invocations. This can be controlled via the `--git-timeout <timeout_seconds>` flag.

```sh
git-mirror -g mirror-test --git-timeout 120
```

This will limit any `git` invocation to 120 seconds. If a `git` command reaches this threshold, the repository will be aborted and the next job in line will be taken up by the worker.

### Following the origin's default branch

Git does not push which branch is the default, so a mirror keeps the default branch it got with
its first push. With `--sync-default-branch`, `git-mirror` switches the destination's default
branch to the origin's whenever they differ (GitLab only):

```sh
git-mirror -g mirror-test --sync-default-branch
```

Branches are pushed before the switch, so it also recovers mirrors whose old default branch was
turned into a tag upstream, which GitLab otherwise rejects. Set `default_branch` in the
description to use another branch than the origin's.

### Description format

For `git-mirror` to mirror a repository it needs to know where to sync from.
In order to achive this `git-mirror` expects the description field of a mirrored project to
be valid [YAML](http://yaml.org/) with at least an `origin` field.

``` yaml
origin: https://git.example.org/my-project.git
```

A list of currently supported fields

- `origin` Source repository to mirror from
- `skip`   Temporarily exclude a project from syncing by adding `skip: true`
- `destination` Reserved for future use
- `lfs` Disable git lfs mirror for a specific repo with `lfs: false` (default is `true`), only relevant if git-mirror is started with `--lfs`
- `refspec` Push only refspec.
  Add the refspec list to use it. Any valid refspec is possible.
  E.g.
  ```yaml
  refspec: ["master", "2.0", "+refs/tags/*:refs/tags/*"]
  ```
  See also https://git-scm.com/book/en/v2/Git-Internals-The-Refspec

  Note: If set, this field would override the default (global) refspec from the command line option `--refspec`, if specified. Multiple refs can be set by repeating the option.

- `default_branch` Branch to use as the destination's default instead of the origin's, only relevant if git-mirror is started with `--sync-default-branch`

Any other fields are ignored

### Mirror to GitHub

`git-mirror` also supports mirroring to GitHub.

This can be done by specifying GitHub as provider:

``` sh
export PRIVATE_TOKEN="<personal-access-token>"
git-mirror -g mirror-test -p GitHub
```

This has been tested against github.com but it might also work with on premise installations of GitHub.

## Container

There is also a container image available. It can be used with docker or podman as follows:

```
docker run -e PRIVATE_TOKEN="x" ghcr.io/bachp/git-mirror git-mirror -g mirror -u http://gitlab.example.com
```

## Building & Installing

In order to build this project you need a least rust v1.18.0. The easiest way to get rust is via: [rustup.rs](http://rustup.rs/)

The project can be built using cargo

```
cargo build
```

## They're using Git Mirror

* [gitlab-mirror-orchestrator](https://gitlab.ow2.org/ow2/gitlab-mirror-orchestrator) tool at OW2 Consortium.

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details
