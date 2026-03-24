## yandex-restream

Small web service that restreams public Yandex Disk downloads. It resolves a public
download URL via the Yandex Disk API and then streams the file back to the client.

### Run

```bash
cargo run
```

Set a custom port (default is `8080`):

```bash
PORT=9000 cargo run
```

### Example

```bash
wget --content-disposition "http://localhost:8080/d/EXAMPLE_ID"
```

### Docker image (Nix)

Build the image:

```bash
nix build .#dockerImage
```

Load it into Docker and run:

```bash
docker load < result
docker run --rm -p 8080:8080 yandex-restream:latest
```

### Docker Compose

```yaml
services:
  yandex-restream:
    image: yandex-restream:latest
    ports:
      - "8080:8080"
    environment:
      RUST_LOG: info
```

### Run with Nix

```bash
nix run .
```

Set a custom port:

```bash
PORT=9000 nix run .
```
