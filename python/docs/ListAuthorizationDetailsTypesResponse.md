# ListAuthorizationDetailsTypesResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | [**List[AuthorizationDetailsType]**](AuthorizationDetailsType.md) |  | [optional] 
**meta** | [**ListAuthorizationDetailsTypesResponseMeta**](ListAuthorizationDetailsTypesResponseMeta.md) |  | [optional] 
**pagination** | [**PaginationMeta**](PaginationMeta.md) |  | [optional] 

## Example

```python
from lumoauth_api_client.models.list_authorization_details_types_response import ListAuthorizationDetailsTypesResponse

# TODO update the JSON string below
json = "{}"
# create an instance of ListAuthorizationDetailsTypesResponse from a JSON string
list_authorization_details_types_response_instance = ListAuthorizationDetailsTypesResponse.from_json(json)
# print the JSON string representation of the object
print(ListAuthorizationDetailsTypesResponse.to_json())

# convert the object into a dict
list_authorization_details_types_response_dict = list_authorization_details_types_response_instance.to_dict()
# create an instance of ListAuthorizationDetailsTypesResponse from a dict
list_authorization_details_types_response_from_dict = ListAuthorizationDetailsTypesResponse.from_dict(list_authorization_details_types_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


