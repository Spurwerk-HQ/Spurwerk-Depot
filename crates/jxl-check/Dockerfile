FROM scratch
COPY --chmod=0555 probe /probe
COPY --chmod=0555 cjxl djxl /
WORKDIR /work
USER 65532:65532
ENTRYPOINT ["/probe"]
