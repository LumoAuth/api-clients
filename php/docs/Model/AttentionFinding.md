# # AttentionFinding

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **int** |  |
**type** | **string** | The kind of finding, for example &#x60;api_key.wide_access&#x60;. |
**source** | **string** |  |
**severity** | **string** |  |
**status** | **string** |  |
**title** | **string** |  |
**why** | **string** | Why this kind of finding matters. | [optional]
**watch** | **string** | What LumoAuth checks here. | [optional]
**facts** | [**\LumoAuth\ApiClient\Model\AttentionFindingFactsInner[]**](AttentionFindingFactsInner.md) |  |
**subject** | [**\LumoAuth\ApiClient\Model\AttentionFindingSubject**](AttentionFindingSubject.md) |  | [optional]
**occurrences** | **int** |  | [optional]
**drill** | **bool** | True for a finding that a practice drill raised. | [optional]
**firstSeenAt** | **\DateTime** |  | [optional]
**lastSeenAt** | **\DateTime** |  | [optional]
**closedAt** | **\DateTime** |  | [optional]
**closedBy** | **string** |  | [optional]
**resolution** | **string** | How the finding was closed, in words. | [optional]
**mayAnswer** | **bool** | True when this caller may answer the open finding. | [optional]
**fix** | [**\LumoAuth\ApiClient\Model\NextStepCardSecondaryAction**](NextStepCardSecondaryAction.md) |  | [optional]
**remedies** | [**\LumoAuth\ApiClient\Model\AttentionFindingRemediesInner[]**](AttentionFindingRemediesInner.md) |  |
**portalUrl** | **string** |  | [optional]

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
