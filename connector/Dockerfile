FROM python:3.12-slim
WORKDIR /app
RUN pip install --no-cache-dir prometheus_client
COPY app.py /app/app.py
EXPOSE 9091
CMD ["python", "app.py"]
