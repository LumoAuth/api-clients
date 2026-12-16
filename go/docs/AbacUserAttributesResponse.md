# AbacUserAttributesResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**UserId** | Pointer to **string** |  | [optional] 
**Attributes** | Pointer to **map[string]interface{}** |  | [optional] 

## Methods

### NewAbacUserAttributesResponse

`func NewAbacUserAttributesResponse() *AbacUserAttributesResponse`

NewAbacUserAttributesResponse instantiates a new AbacUserAttributesResponse object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAbacUserAttributesResponseWithDefaults

`func NewAbacUserAttributesResponseWithDefaults() *AbacUserAttributesResponse`

NewAbacUserAttributesResponseWithDefaults instantiates a new AbacUserAttributesResponse object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetUserId

`func (o *AbacUserAttributesResponse) GetUserId() string`

GetUserId returns the UserId field if non-nil, zero value otherwise.

### GetUserIdOk

`func (o *AbacUserAttributesResponse) GetUserIdOk() (*string, bool)`

GetUserIdOk returns a tuple with the UserId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetUserId

`func (o *AbacUserAttributesResponse) SetUserId(v string)`

SetUserId sets UserId field to given value.

### HasUserId

`func (o *AbacUserAttributesResponse) HasUserId() bool`

HasUserId returns a boolean if a field has been set.

### GetAttributes

`func (o *AbacUserAttributesResponse) GetAttributes() map[string]interface{}`

GetAttributes returns the Attributes field if non-nil, zero value otherwise.

### GetAttributesOk

`func (o *AbacUserAttributesResponse) GetAttributesOk() (*map[string]interface{}, bool)`

GetAttributesOk returns a tuple with the Attributes field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAttributes

`func (o *AbacUserAttributesResponse) SetAttributes(v map[string]interface{})`

SetAttributes sets Attributes field to given value.

### HasAttributes

`func (o *AbacUserAttributesResponse) HasAttributes() bool`

HasAttributes returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


