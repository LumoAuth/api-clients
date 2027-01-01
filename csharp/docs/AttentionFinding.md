# LumoAuth.ApiClient.Model.AttentionFinding

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Id** | **long** |  | 
**Type** | **string** | The kind of finding, for example &#x60;api_key.wide_access&#x60;. | 
**Source** | **string** |  | 
**Severity** | **string** |  | 
**Status** | **string** |  | 
**Title** | **string** |  | 
**Why** | **string** | Why this kind of finding matters. | [optional] 
**Watch** | **string** | What LumoAuth checks here. | [optional] 
**Facts** | [**List&lt;AttentionFindingFactsInner&gt;**](AttentionFindingFactsInner.md) |  | 
**Subject** | [**AttentionFindingSubject**](AttentionFindingSubject.md) |  | [optional] 
**Occurrences** | **int** |  | [optional] 
**Drill** | **bool** | True for a finding that a practice drill raised. | [optional] 
**FirstSeenAt** | **DateTime** |  | [optional] 
**LastSeenAt** | **DateTime** |  | [optional] 
**ClosedAt** | **DateTime?** |  | [optional] 
**ClosedBy** | **string** |  | [optional] 
**Resolution** | **string** | How the finding was closed, in words. | [optional] 
**MayAnswer** | **bool** | True when this caller may answer the open finding. | [optional] 
**Fix** | [**NextStepCardSecondaryAction**](NextStepCardSecondaryAction.md) |  | [optional] 
**Remedies** | [**List&lt;AttentionFindingRemediesInner&gt;**](AttentionFindingRemediesInner.md) |  | 
**PortalUrl** | **string** |  | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

