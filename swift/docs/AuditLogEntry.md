# AuditLogEntry

## Properties
Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **Int** |  | 
**createdAt** | **Date** |  | 
**eventType** | **String** |  | [optional] 
**action** | **String** |  | [optional] 
**severity** | **String** |  | [optional] 
**message** | **String** |  | [optional] 
**actorId** | **String** |  | [optional] 
**actorName** | **String** |  | [optional] 
**actorType** | **String** |  | [optional] 
**authMethod** | **String** |  | [optional] 
**targetType** | **String** |  | [optional] 
**targetId** | **String** |  | [optional] 
**targetName** | **String** |  | [optional] 
**ipAddress** | **String** |  | [optional] 
**traceId** | **String** | W3C trace ID (32 hex characters) of the request that wrote the entry, from its traceparent header; null when the request carried none | [optional] 
**eventTime** | **Date** | Detailed responses only | [optional] 
**durationMs** | **Int** | Detailed responses only | [optional] 
**initiatedBy** | **String** | Detailed responses only | [optional] 
**clientId** | **String** | Detailed responses only | [optional] 
**userAgent** | **String** | Detailed responses only | [optional] 
**geoLocation** | **[String: AnyCodable]** | Detailed responses only | [optional] 
**sessionId** | **String** | Detailed responses only | [optional] 
**requestId** | **String** | Detailed responses only | [optional] 
**status** | **String** | Result of the event: success, failure, pending or partial | [optional] 
**errorCode** | **String** | Cause code of a refused request, for example redirect_uri_mismatch; null when the entry has none | [optional] 
**statusReason** | **String** | Detailed responses only | [optional] 
**oldValue** | **[String: AnyCodable]** | Detailed responses only | [optional] 
**newValue** | **[String: AnyCodable]** | Detailed responses only | [optional] 
**changes** | **[String: AnyCodable]** | Detailed responses only | [optional] 
**context** | **[String: AnyCodable]** | Detailed responses only | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


