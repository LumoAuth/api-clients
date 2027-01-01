# GetAttentionSummaryResponseDataOpen


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**total** | **int** |  | [optional] 
**critical** | **int** |  | [optional] 
**high** | **int** |  | [optional] 
**medium** | **int** |  | [optional] 
**low** | **int** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.get_attention_summary_response_data_open import GetAttentionSummaryResponseDataOpen

# TODO update the JSON string below
json = "{}"
# create an instance of GetAttentionSummaryResponseDataOpen from a JSON string
get_attention_summary_response_data_open_instance = GetAttentionSummaryResponseDataOpen.from_json(json)
# print the JSON string representation of the object
print(GetAttentionSummaryResponseDataOpen.to_json())

# convert the object into a dict
get_attention_summary_response_data_open_dict = get_attention_summary_response_data_open_instance.to_dict()
# create an instance of GetAttentionSummaryResponseDataOpen from a dict
get_attention_summary_response_data_open_from_dict = GetAttentionSummaryResponseDataOpen.from_dict(get_attention_summary_response_data_open_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


