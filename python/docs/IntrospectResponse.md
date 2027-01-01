# IntrospectResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**active** | **bool** |  | 
**token_type** | **str** | Bearer for access tokens; refresh_token for refresh tokens. | [optional] 
**scope** | **str** | Space-separated scopes. | [optional] 
**client_id** | **str** |  | [optional] 
**sub** | **str** | User id, or client_… / agent_… for non-user subjects. | [optional] 
**username** | **str** | The user&#39;s e-mail address: only for a user token that carries the email scope (as UserInfo releases the address), opaque or JWT. | [optional] 
**exp** | **int** | Expiry, Unix seconds. | [optional] 
**iat** | **int** | Issued-at, Unix seconds. | [optional] 
**nbf** | **int** | Not-before, Unix seconds (JWT tokens only). | [optional] 
**iss** | **str** | Issuer identifier of this organization. | [optional] 
**aud** | [**IntrospectResponseAud**](IntrospectResponseAud.md) |  | [optional] 
**jti** | **str** | JWT id (JWT tokens only). | [optional] 
**act** | **object** | RFC 8693 actor of a delegated access token (token exchange, or a redeemed identity assertion), with earlier actors nested under &#x60;act&#x60;. JWT and opaque tokens. | [optional] 
**subject_origin** | [**IntrospectResponseSubjectOrigin**](IntrospectResponseSubjectOrigin.md) |  | [optional] 
**authorization_details** | **List[Dict[str, object]]** | RFC 9396 §9.2: the authorization details of the token, when it has any: what the person approved in a user sign-in (for a refresh token, the whole grant; for an access token, what its token request asked for), or the approved request of an agent&#39;s just-in-time token. JWT and opaque tokens. | [optional] 

## Example

```python
from lumoauth_api_client.models.introspect_response import IntrospectResponse

# TODO update the JSON string below
json = "{}"
# create an instance of IntrospectResponse from a JSON string
introspect_response_instance = IntrospectResponse.from_json(json)
# print the JSON string representation of the object
print(IntrospectResponse.to_json())

# convert the object into a dict
introspect_response_dict = introspect_response_instance.to_dict()
# create an instance of IntrospectResponse from a dict
introspect_response_from_dict = IntrospectResponse.from_dict(introspect_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


