# AttentionFindingRemediesInnerApi

The Admin API route that does this remedy. Null when only the portal offers it.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**route** | **str** |  | [optional] 
**method** | **str** |  | [optional] 
**path** | **str** |  | [optional] 
**tool** | **str** | The tool of the LumoAuth MCP server for the same route. | [optional] 

## Example

```python
from lumoauth_api_client.models.attention_finding_remedies_inner_api import AttentionFindingRemediesInnerApi

# TODO update the JSON string below
json = "{}"
# create an instance of AttentionFindingRemediesInnerApi from a JSON string
attention_finding_remedies_inner_api_instance = AttentionFindingRemediesInnerApi.from_json(json)
# print the JSON string representation of the object
print(AttentionFindingRemediesInnerApi.to_json())

# convert the object into a dict
attention_finding_remedies_inner_api_dict = attention_finding_remedies_inner_api_instance.to_dict()
# create an instance of AttentionFindingRemediesInnerApi from a dict
attention_finding_remedies_inner_api_from_dict = AttentionFindingRemediesInnerApi.from_dict(attention_finding_remedies_inner_api_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


