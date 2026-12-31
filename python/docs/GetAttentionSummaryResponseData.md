# GetAttentionSummaryResponseData


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**score** | **int** |  | [optional] 
**var_raise** | [**List[GetAttentionSummaryResponseDataRaiseItem]**](GetAttentionSummaryResponseDataRaiseItem.md) |  | [optional] 
**clear_weeks** | **int** |  | [optional] 
**open** | [**GetAttentionSummaryResponseDataOpen**](GetAttentionSummaryResponseDataOpen.md) |  | [optional] 
**last_checked_at** | **datetime** |  | [optional] 
**checks** | **List[str]** | What LumoAuth checks for this caller | [optional] 
**portal_url** | **str** |  | [optional] 
**generated_at** | **datetime** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.get_attention_summary_response_data import GetAttentionSummaryResponseData

# TODO update the JSON string below
json = "{}"
# create an instance of GetAttentionSummaryResponseData from a JSON string
get_attention_summary_response_data_instance = GetAttentionSummaryResponseData.from_json(json)
# print the JSON string representation of the object
print(GetAttentionSummaryResponseData.to_json())

# convert the object into a dict
get_attention_summary_response_data_dict = get_attention_summary_response_data_instance.to_dict()
# create an instance of GetAttentionSummaryResponseData from a dict
get_attention_summary_response_data_from_dict = GetAttentionSummaryResponseData.from_dict(get_attention_summary_response_data_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


