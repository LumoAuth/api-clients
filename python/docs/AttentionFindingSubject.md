# AttentionFindingSubject


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**type** | **str** |  | [optional] 
**id** | **str** |  | [optional] 
**name** | **str** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.attention_finding_subject import AttentionFindingSubject

# TODO update the JSON string below
json = "{}"
# create an instance of AttentionFindingSubject from a JSON string
attention_finding_subject_instance = AttentionFindingSubject.from_json(json)
# print the JSON string representation of the object
print(AttentionFindingSubject.to_json())

# convert the object into a dict
attention_finding_subject_dict = attention_finding_subject_instance.to_dict()
# create an instance of AttentionFindingSubject from a dict
attention_finding_subject_from_dict = AttentionFindingSubject.from_dict(attention_finding_subject_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


