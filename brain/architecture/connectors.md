# Connector integrity

Setup retrieves the three signed archives and keyring before any private inputs.
The digest pins identify one snapshot. Loading verifies those same archive bytes,
then extracts only sources and dependency lists into a temporary directory.
The application uses WoobBase without a persistent backend configuration.

## Sources

[Bootstrap](../../mise-tasks/setup) and [loader](../../hoardling/connectors.py).
