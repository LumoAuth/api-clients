# AttentionFinding

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **i64** |  | 
**r#type** | **String** | The kind of finding, for example `api_key.wide_access`. | 
**source** | **String** |  | 
**severity** | **String** |  | 
**status** | **String** |  | 
**title** | **String** |  | 
**why** | Option<**String**> | Why this kind of finding matters. | [optional]
**watch** | Option<**String**> | What LumoAuth checks here. | [optional]
**facts** | [**Vec<models::AttentionFindingFactsInner>**](AttentionFinding_facts_inner.md) |  | 
**subject** | Option<[**models::AttentionFindingSubject**](AttentionFinding_subject.md)> |  | [optional]
**occurrences** | Option<**i32**> |  | [optional]
**drill** | Option<**bool**> | True for a finding that a practice drill raised. | [optional]
**first_seen_at** | Option<**String**> |  | [optional]
**last_seen_at** | Option<**String**> |  | [optional]
**closed_at** | Option<**String**> |  | [optional]
**closed_by** | Option<**String**> |  | [optional]
**resolution** | Option<**String**> | How the finding was closed, in words. | [optional]
**may_answer** | Option<**bool**> | True when this caller may answer the open finding. | [optional]
**fix** | Option<[**models::NextStepCardSecondaryAction**](NextStepCard_secondaryAction.md)> |  | [optional]
**remedies** | [**Vec<models::AttentionFindingRemediesInner>**](AttentionFinding_remedies_inner.md) |  | 
**portal_url** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


