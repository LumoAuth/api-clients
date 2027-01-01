# AttentionFinding


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **int** |  | 
**type** | **str** | The kind of finding, for example &#x60;api_key.wide_access&#x60;. | 
**source** | **str** |  | 
**severity** | **str** |  | 
**status** | **str** |  | 
**title** | **str** |  | 
**why** | **str** | Why this kind of finding matters. | [optional] 
**watch** | **str** | What LumoAuth checks here. | [optional] 
**facts** | [**List[AttentionFindingFactsInner]**](AttentionFindingFactsInner.md) |  | 
**subject** | [**AttentionFindingSubject**](AttentionFindingSubject.md) |  | [optional] 
**occurrences** | **int** |  | [optional] 
**drill** | **bool** | True for a finding that a practice drill raised. | [optional] 
**first_seen_at** | **datetime** |  | [optional] 
**last_seen_at** | **datetime** |  | [optional] 
**closed_at** | **datetime** |  | [optional] 
**closed_by** | **str** |  | [optional] 
**resolution** | **str** | How the finding was closed, in words. | [optional] 
**may_answer** | **bool** | True when this caller may answer the open finding. | [optional] 
**fix** | [**NextStepCardSecondaryAction**](NextStepCardSecondaryAction.md) |  | [optional] 
**remedies** | [**List[AttentionFindingRemediesInner]**](AttentionFindingRemediesInner.md) |  | 
**portal_url** | **str** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.attention_finding import AttentionFinding

# TODO update the JSON string below
json = "{}"
# create an instance of AttentionFinding from a JSON string
attention_finding_instance = AttentionFinding.from_json(json)
# print the JSON string representation of the object
print(AttentionFinding.to_json())

# convert the object into a dict
attention_finding_dict = attention_finding_instance.to_dict()
# create an instance of AttentionFinding from a dict
attention_finding_from_dict = AttentionFinding.from_dict(attention_finding_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


