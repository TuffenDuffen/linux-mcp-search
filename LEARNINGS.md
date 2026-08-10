# Notes

## The need for chunking
811 of the 57711 files in manpagecontents are larger than 32000 tokens for voyage-4-large, which means they need to be split into chunks in order to get the right embeddings

In total, the token count of all of manpagecontents is 190993110 tokens at 4 Aug, sitting just below the free trial

Chunking is also needed to deliver the right part of the manpage, we won't save any tokens if we always load the entire page. 

### How to chunk
Since the manpages are all dense and highly structured, the regular approach of fitting as many words as possible into 512 tokens won't work. Since paragraphs are so short, the chunks will be misaligned and include irrelevant information

## Not all manpages are relevant
All manpages in section 3, ending in .3*.en.html, document libraries and are basically irrelevant to the AI, at least for a test. This is about 2/3 of all of debian's manpages. 

Some of the pages are empty, giving an output file of size 13.

Some manpages are invalid.

Some manpages contain very little information, only documenting a single subcommand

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
