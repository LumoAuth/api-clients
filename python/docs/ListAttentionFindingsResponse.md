# ListAttentionFindingsResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | [**List[AttentionFinding]**](AttentionFinding.md) |  | [optional] 
**meta** | [**PaginationMeta**](PaginationMeta.md) |  | [optional] 
**pagination** | [**PaginationMeta**](PaginationMeta.md) |  | [optional] 
**resource_type** | **str** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.list_attention_findings_response import ListAttentionFindingsResponse

# TODO update the JSON string below
json = "{}"
# create an instance of ListAttentionFindingsResponse from a JSON string
list_attention_findings_response_instance = ListAttentionFindingsResponse.from_json(json)
# print the JSON string representation of the object
print(ListAttentionFindingsResponse.to_json())

# convert the object into a dict
list_attention_findings_response_dict = list_attention_findings_response_instance.to_dict()
# create an instance of ListAttentionFindingsResponse from a dict
list_attention_findings_response_from_dict = ListAttentionFindingsResponse.from_dict(list_attention_findings_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


