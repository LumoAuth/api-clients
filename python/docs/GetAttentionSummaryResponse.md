# GetAttentionSummaryResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | [**GetAttentionSummaryResponseData**](GetAttentionSummaryResponseData.md) |  | [optional] 

## Example

```python
from lumoauth_api_client.models.get_attention_summary_response import GetAttentionSummaryResponse

# TODO update the JSON string below
json = "{}"
# create an instance of GetAttentionSummaryResponse from a JSON string
get_attention_summary_response_instance = GetAttentionSummaryResponse.from_json(json)
# print the JSON string representation of the object
print(GetAttentionSummaryResponse.to_json())

# convert the object into a dict
get_attention_summary_response_dict = get_attention_summary_response_instance.to_dict()
# create an instance of GetAttentionSummaryResponse from a dict
get_attention_summary_response_from_dict = GetAttentionSummaryResponse.from_dict(get_attention_summary_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


