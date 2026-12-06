# STEP reader image: OpenCascade (LGPL) through the cadquery-ocp wheel, run as a separate program.
FROM python:3.12-slim
RUN apt-get update && apt-get install -y --no-install-recommends libgl1 libglu1-mesa libxrender1 libxext6 libx11-6 libxcb1 && rm -rf /var/lib/apt/lists/*
RUN pip install --no-cache-dir cadquery-ocp==7.9.3.1.1
COPY step_to_json.py /app/step_to_json.py
ENTRYPOINT ["python", "-I", "/app/step_to_json.py"]
