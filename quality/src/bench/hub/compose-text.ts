// The Compose texts that the operations send: a file as long as one of a large project, and one long `docker run` command.
const service = (i: number): string => `  service-${i}:
    image: registry.example.test/project/service-${i}:1.${i}.0
    restart: unless-stopped
    depends_on: [service-0]
    environment:
      DATABASE_URL: postgres://app:\${DB_PASSWORD}@service-0/app
      LOG_LEVEL: info
    ports:
      - "127.0.0.1:${8000 + i}:8080"
    volumes:
      - data-${i}:/data
    healthcheck:
      test: ["CMD-SHELL", "curl -f localhost:8080/health"]
      interval: 30s
      retries: 3`;
const numbers = (count: number): number[] => Array.from({ length: count }, (_, i) => i);

/** 20 services in 322 lines, with no problem in it. */
export const COMPOSE_FILE = ["services:", ...numbers(20).map(service), "volumes:", ...numbers(20).map((i) => `  data-${i}:`)].join("\n") + "\n";
/** 35 options, 30 of them ports, folders and variables. */
export const DOCKER_RUN = [
  "docker run -d --name media --restart unless-stopped --memory 2g --network media",
  ...numbers(10).map((i) => `-p ${9000 + i}:${9000 + i} -v /srv/media/${i}:/library/${i}:ro -e OPTION_${i}='value ${i}'`),
  "registry.example.test/media/server:4.1.0 serve --port 9000",
].join(" \\\n  ");
