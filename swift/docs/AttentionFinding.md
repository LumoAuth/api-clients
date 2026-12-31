# AttentionFinding

## Properties
Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **Int64** |  | 
**type** | **String** | The kind of finding, for example &#x60;api_key.wide_access&#x60;. | 
**source** | **String** |  | 
**severity** | **String** |  | 
**status** | **String** |  | 
**title** | **String** |  | 
**why** | **String** | Why this kind of finding matters. | [optional] 
**watch** | **String** | What LumoAuth checks here. | [optional] 
**facts** | [AttentionFindingFactsInner] |  | 
**subject** | [**AttentionFindingSubject**](AttentionFindingSubject.md) |  | [optional] 
**occurrences** | **Int** |  | [optional] 
**drill** | **Bool** | True for a finding that a practice drill raised. | [optional] 
**firstSeenAt** | **Date** |  | [optional] 
**lastSeenAt** | **Date** |  | [optional] 
**closedAt** | **Date** |  | [optional] 
**closedBy** | **String** |  | [optional] 
**resolution** | **String** | How the finding was closed, in words. | [optional] 
**mayAnswer** | **Bool** | True when this caller may answer the open finding. | [optional] 
**fix** | [**NextStepCardSecondaryAction**](NextStepCardSecondaryAction.md) |  | [optional] 
**remedies** | [AttentionFindingRemediesInner] |  | 
**portalUrl** | **String** |  | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


