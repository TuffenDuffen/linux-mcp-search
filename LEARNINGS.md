# Notes

## Poor performance on sequential scan with 1M vectors when available RAM < 6GB
When the entire table can't fit in cache, performance drops by 5x, 3sec to 16sec per query.

## Building HNSW index on weak hardware is obnoxiously slow
When out of maintenance_work_mem, index builds slow down drastically. Build times can reach over 1h

## No performance gain from negative dot product (inner product) vs cosine distance
When computing, both functions use a loop loading 2 values from the vectors.
Cosine also computes two norms using these two values
Both have the same memory bandwidth usage which bottlenecks for high-dim vectors.
When using an index, dot product is alwayse used for traversal and cosine is only calculated for the surfaced vectors.

## Podman-compose has issues
Podman-compose from debian packages is not compatible with modern docker-compose, and it seems that port forwarding does not work.
It also seems that you need to run your container as root for port mapping to work.
