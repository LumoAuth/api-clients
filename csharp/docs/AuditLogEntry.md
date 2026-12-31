# LumoAuth.ApiClient.Model.AuditLogEntry

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Id** | **int** |  | 
**CreatedAt** | **DateTime** |  | 
**EventType** | **string** |  | [optional] 
**Action** | **string** |  | [optional] 
**Severity** | **string** |  | [optional] 
**Message** | **string** |  | [optional] 
**ActorId** | **string** |  | [optional] 
**ActorName** | **string** |  | [optional] 
**ActorType** | **string** |  | [optional] 
**AuthMethod** | **string** |  | [optional] 
**TargetType** | **string** |  | [optional] 
**TargetId** | **string** |  | [optional] 
**TargetName** | **string** |  | [optional] 
**IpAddress** | **string** |  | [optional] 
**TraceId** | **string** | W3C trace ID (32 hex characters) of the request that wrote the entry, from its traceparent header; null when the request carried none | [optional] 
**EventTime** | **DateTime?** | Detailed responses only | [optional] 
**DurationMs** | **int?** | Detailed responses only | [optional] 
**InitiatedBy** | **string** | Detailed responses only | [optional] 
**ClientId** | **string** | Detailed responses only | [optional] 
**UserAgent** | **string** | Detailed responses only | [optional] 
**GeoLocation** | **Dictionary&lt;string, Object&gt;** | Detailed responses only | [optional] 
**SessionId** | **string** | Detailed responses only | [optional] 
**RequestId** | **string** | Detailed responses only | [optional] 
**Status** | **string** | Result of the event: success, failure, pending or partial | [optional] 
**ErrorCode** | **string** | Cause code of a refused request, for example redirect_uri_mismatch; null when the entry has none | [optional] 
**StatusReason** | **string** | Detailed responses only | [optional] 
**OldValue** | **Dictionary&lt;string, Object&gt;** | Detailed responses only | [optional] 
**NewValue** | **Dictionary&lt;string, Object&gt;** | Detailed responses only | [optional] 
**Changes** | **Dictionary&lt;string, Object&gt;** | Detailed responses only | [optional] 
**Context** | **Dictionary&lt;string, Object&gt;** | Detailed responses only | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

