# Builds from the root of the repository, because the service uses its
# libraries:
#   docker build --file services/sample-service/Dockerfile --tag sample-service .

FROM oven/bun:1.4.4-alpine@sha256:4cf82f5686b196504fe119db3fcd9185b191f82ece82c40680e597228ec6070a AS build
WORKDIR /repository
COPY . .
RUN bun install --frozen-lockfile --ignore-scripts
RUN bun run --cwd services/sample-service build

# The bundle holds everything the service needs, so nothing is installed here.
FROM oven/bun:1.4.4-alpine@sha256:4cf82f5686b196504fe119db3fcd9185b191f82ece82c40680e597228ec6070a
WORKDIR /app
COPY --from=build /repository/services/sample-service/dist ./
ENV HOST=0.0.0.0 PORT=3001
USER bun
EXPOSE 3001
CMD ["bun", "server.js"]
