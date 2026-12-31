

# AuditLogEntry


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**id** | **Integer** |  |  |
|**createdAt** | **OffsetDateTime** |  |  |
|**eventType** | **String** |  |  [optional] |
|**action** | **String** |  |  [optional] |
|**severity** | **String** |  |  [optional] |
|**message** | **String** |  |  [optional] |
|**actorId** | **String** |  |  [optional] |
|**actorName** | **String** |  |  [optional] |
|**actorType** | **String** |  |  [optional] |
|**authMethod** | **String** |  |  [optional] |
|**targetType** | **String** |  |  [optional] |
|**targetId** | **String** |  |  [optional] |
|**targetName** | **String** |  |  [optional] |
|**ipAddress** | **String** |  |  [optional] |
|**traceId** | **String** | W3C trace ID (32 hex characters) of the request that wrote the entry, from its traceparent header; null when the request carried none |  [optional] |
|**eventTime** | **OffsetDateTime** | Detailed responses only |  [optional] |
|**durationMs** | **Integer** | Detailed responses only |  [optional] |
|**initiatedBy** | **String** | Detailed responses only |  [optional] |
|**clientId** | **String** | Detailed responses only |  [optional] |
|**userAgent** | **String** | Detailed responses only |  [optional] |
|**geoLocation** | **Map&lt;String, Object&gt;** | Detailed responses only |  [optional] |
|**sessionId** | **String** | Detailed responses only |  [optional] |
|**requestId** | **String** | Detailed responses only |  [optional] |
|**status** | **String** | Result of the event: success, failure, pending or partial |  [optional] |
|**errorCode** | **String** | Cause code of a refused request, for example redirect_uri_mismatch; null when the entry has none |  [optional] |
|**statusReason** | **String** | Detailed responses only |  [optional] |
|**oldValue** | **Map&lt;String, Object&gt;** | Detailed responses only |  [optional] |
|**newValue** | **Map&lt;String, Object&gt;** | Detailed responses only |  [optional] |
|**changes** | **Map&lt;String, Object&gt;** | Detailed responses only |  [optional] |
|**context** | **Map&lt;String, Object&gt;** | Detailed responses only |  [optional] |



