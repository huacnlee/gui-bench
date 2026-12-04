# The explorer on Cloudflare

A Worker on <https://gui-bench.nsh.dev> forwards every request to one Cloudflare
Container that runs the image of `explorer/Dockerfile` with the runs inside.
Wrangler deploys it to the account LBSG, which holds the `nsh.dev` zone.

The image builds on GitHub Actions (`.github/workflows/explorer-deploy.yml`), so
the machine that deploys needs no Docker:

```sh
just results-upload t13032-main   # on the host with the run: publish it as a data release
just deploy-cf                    # build the image with the runs and deploy it
```

- The data release `results` holds one `<run>.tar.gz` per run. The newest
  `run.json` becomes `/latest`.
- The repository secret `CLOUDFLARE_API_TOKEN` is a token of LBSG with the
  permissions *Workers Scripts: Edit*, *Containers: Edit*, *Workers Routes:
  Edit* (zone `nsh.dev`) and *Zone: Read*.

The first request after a deploy or an idle period starts the container and
waits for `/healthz`, which takes some seconds.
