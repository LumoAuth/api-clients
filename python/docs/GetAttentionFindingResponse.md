# GetAttentionFindingResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | [**AttentionFinding**](AttentionFinding.md) |  | [optional] 

## Example

```python
from lumoauth_api_client.models.get_attention_finding_response import GetAttentionFindingResponse

# TODO update the JSON string below
json = "{}"
# create an instance of GetAttentionFindingResponse from a JSON string
get_attention_finding_response_instance = GetAttentionFindingResponse.from_json(json)
# print the JSON string representation of the object
print(GetAttentionFindingResponse.to_json())

# convert the object into a dict
get_attention_finding_response_dict = get_attention_finding_response_instance.to_dict()
# create an instance of GetAttentionFindingResponse from a dict
get_attention_finding_response_from_dict = GetAttentionFindingResponse.from_dict(get_attention_finding_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


