FROM python:3.11-slim
WORKDIR /app
COPY agent.py /app/agent.py
RUN apt-get update && apt-get install -y --no-install-recommends \
	iproute2 wireguard-tools ca-certificates && \
	rm -rf /var/lib/apt/lists/*
RUN pip install --no-cache-dir requests prometheus_client
ENV COSIGN_VERSION=1.14.0
RUN curl -sSL -o /usr/local/bin/cosign https://github.com/sigstore/cosign/releases/download/v${COSIGN_VERSION}/cosign-linux-amd64 \
	&& chmod +x /usr/local/bin/cosign
EXPOSE 9092
CMD ["python3", "/app/agent.py"]
