# AttentionFindingRemediesInner


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**key** | **str** |  | [optional] 
**label** | **str** |  | [optional] 
**effect** | **str** |  | [optional] 
**undo** | **str** |  | [optional] 
**removes_access** | **bool** |  | [optional] 
**api** | [**AttentionFindingRemediesInnerApi**](AttentionFindingRemediesInnerApi.md) |  | [optional] 
**portal_url** | **str** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.attention_finding_remedies_inner import AttentionFindingRemediesInner

# TODO update the JSON string below
json = "{}"
# create an instance of AttentionFindingRemediesInner from a JSON string
attention_finding_remedies_inner_instance = AttentionFindingRemediesInner.from_json(json)
# print the JSON string representation of the object
print(AttentionFindingRemediesInner.to_json())

# convert the object into a dict
attention_finding_remedies_inner_dict = attention_finding_remedies_inner_instance.to_dict()
# create an instance of AttentionFindingRemediesInner from a dict
attention_finding_remedies_inner_from_dict = AttentionFindingRemediesInner.from_dict(attention_finding_remedies_inner_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


