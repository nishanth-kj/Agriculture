"""Internal, service-to-service inference API (ADR-0004, #41).

Only the Rust API / agriculture-api worker call these endpoints. Every request must carry the
shared `X-Service-Token`; the service is stateless and never writes domain data.
"""
