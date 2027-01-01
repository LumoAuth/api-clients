# ListExternalUserIssuersResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | **List[object]** |  | [optional] 
**total** | **int** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.list_external_user_issuers_response import ListExternalUserIssuersResponse

# TODO update the JSON string below
json = "{}"
# create an instance of ListExternalUserIssuersResponse from a JSON string
list_external_user_issuers_response_instance = ListExternalUserIssuersResponse.from_json(json)
# print the JSON string representation of the object
print(ListExternalUserIssuersResponse.to_json())

# convert the object into a dict
list_external_user_issuers_response_dict = list_external_user_issuers_response_instance.to_dict()
# create an instance of ListExternalUserIssuersResponse from a dict
list_external_user_issuers_response_from_dict = ListExternalUserIssuersResponse.from_dict(list_external_user_issuers_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


