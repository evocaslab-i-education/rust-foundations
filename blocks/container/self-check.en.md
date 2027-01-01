# Self-check: your service in a container

Answer in your own words before you open an answer.

## Why are there two `FROM` lines?

### Answer

The first stage needs compilers and sources, the finished image does not. What is not copied over is not in it.

## `docker ps` says healthy, but nobody can reach the service. How can that be?

### Answer

The check runs inside the container. If the service listens on the container's own `127.0.0.1`, it reaches itself, and nobody else does. A forgotten `-p` looks the same.

## You delete a container. Which data is gone?

### Answer

Everything the program wrote into the container itself. What is in a volume stays.

## Why is a password in `ENV` or `ARG` a mistake, even if the image is not public?

### Answer

It becomes part of the image, and everybody who gets the image can read it. And to change it you would have to build anew.

## What does the list form of `ENTRYPOINT` have to do with a clean stop?

### Answer

With the list your program is the main process and gets `SIGTERM`. Without it a shell stands in between and does not pass the signal on.
